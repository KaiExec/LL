import { invoke } from "@tauri-apps/api/core";
import { ref, shallowRef } from "vue";
import dayjs from "dayjs";

enum recorderStates {
  idle,
  active,
  busying,
}
export enum triggerModes {
  save,
  destroy,
}

interface triggerOptions {
  filename?: string;
  triggerMode?: triggerModes;
}

export interface recordInterface {
  readonly state: recorderStates;
  readonly res: Blob | null;
  readonly trigger: (option?: triggerOptions) => Promise<void>;
  readonly audioPermission: boolean;
}

export const createRecorder = (): recordInterface => {
  const state = ref<recorderStates>(recorderStates.idle);
  let res = shallowRef<Blob | null>(null);
  let stream: MediaStream | null = null;
  const audioPermission = ref<boolean>(false);
  let recorder: MediaRecorder | null = null;
  let chunks: Blob[] = [];
  let filename_full: string = "Untitled.m4a";
  // Destruct into filename and triggerMode
  const trigger = async ({
    filename = "Untitled",
    triggerMode = triggerModes.save,
  }: triggerOptions = {}): Promise<void> => {
    if (state.value === recorderStates.idle) {
      // Mutex
      state.value = recorderStates.busying;
      // Handle filename
      filename_full =
        filename + "-" + dayjs().format("YYYY_MM_DD_HH_mm_ss") + ".m4a";
      console.log("Full FileName: ", filename_full);
      // Clear Old data
      res.value = null;
      // Start Recording
      // Get Stream
      try {
        stream = await navigator.mediaDevices.getUserMedia({ audio: true });
        audioPermission.value = true;
      } catch (error) {
        console.log("Got Audio Permisson Failed: ", error);
        // Pop a window to complain------RUST
        state.value = recorderStates.idle;
        return;
      }
      // Build Recorder
      try {
        recorder = new MediaRecorder(stream);
      } catch (error) {
        console.log("Build Recorder Failed", error);
        // Pop a window to complain------RUST
        stream.getTracks().forEach((t) => t.stop());
        state.value = recorderStates.idle;
        return;
      }
      recorder.ondataavailable = (e) => {
        if (e.data.size) {
          chunks.push(e.data);
        }
      };
      recorder.start();
      console.log("Recorder State: ", recorder.state);
      state.value = recorderStates.active;
    } else if (state.value === recorderStates.active) {
      // Mutex
      state.value = recorderStates.busying;
      // Release stream and recorder
      await new Promise<void>((resolved) => {
        recorder!.onstop = async () => {
          if (stream) {
            stream.getTracks().forEach((t) => t.stop());
          }
          recorder = null;
          // Save or Destroy
          if (triggerMode !== triggerModes.destroy) {
            // Save data
            res.value = new Blob(chunks, { type: "audio/mp4" });
            const arrayBuffer = await res.value.arrayBuffer();
            const uint8Array = new Uint8Array(arrayBuffer);

            invoke("store_recording", {
              filename: filename_full,
              data: uint8Array,
            });
          }
          chunks.length = 0;
          state.value = recorderStates.idle;
          resolved();
        };
        console.log("Stoping Recording");

        recorder!.stop();
      });
    } else if (state.value === recorderStates.busying) {
      console.log("Threat is busying! Wait a Second");
    }
  };
  return {
    get audioPermission() {
      return audioPermission.value;
    },
    get state() {
      return state.value;
    },
    get res() {
      return res.value;
    },
    get trigger() {
      return trigger;
    },
  };
};
