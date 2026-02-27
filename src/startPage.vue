<template>
  <div
    class="inset-0 pt-[env(safe-area-inset-top)] fixed h-full z-0 overflow-auto bg-[#93a603]"
  >
    <div class="container">
      <p
        class="text-center text-3xl font-bold bg-gradient-to-t from-pink-200 to-yellow-200 bg-clip-text text-transparent"
      >
        The Letters for My Lovers💛
      </p>
    </div>
    <div
      class="flex flex-col items-center w-2/3 h-auto mx-auto p-4 rounded-lg justify-center text-white"
    >
      <div class="flex items-center flex-nowrap font-mono text-4xl font-bold">
        <input
          v-model="timerData.hours"
          type="text"
          inputmode="numeric"
          maxlength="1"
          class="timer-input w-8 bg-transparent text-center focus:outline-none focus:bg-blue-600 rounded transition-colors"
          @input="handleInput($event, 'hours', 5)"
          @blur="formatValue('hours')"
        />

        <span class="mx-1 opacity-70">:</span>

        <input
          v-model="timerData.minutes"
          type="text"
          inputmode="numeric"
          maxlength="2"
          class="timer-input w-14 bg-transparent text-center focus:outline-none focus:bg-blue-600 rounded transition-colors"
          @input="handleInput($event, 'minutes', 59)"
          @blur="formatValue('minutes')"
        />

        <span class="mx-1 opacity-70">:</span>

        <input
          v-model="timerData.seconds"
          type="text"
          inputmode="numeric"
          maxlength="2"
          class="timer-input w-14 bg-transparent text-center focus:outline-none focus:bg-blue-600 rounded transition-colors"
          @input="handleInput($event, 'seconds', 59)"
          @blur="formatValue('seconds')"
        />
      </div>
      <div class="mt-4 flex gap-4">
        <button
          @click="
            () => {
              if (timerMode === 'countDown') {
                timerMode = 'countUp';
              } else {
                timerMode = 'countDown';
              }
            }
          "
          :disabled="isTiming"
          class="px-4 py-2 text-sm font-medium border border-white/30 hover:bg-white/10 active:scale-95 rounded-lg transition-all"
        >
          {{ timerMode + "✅" }}
        </button>

        <button
          :disabled="timerMode == 'countDown' && totalSeconds === 0"
          ref="timerTriggerBtn"
          @click="handleTimerTrigger"
          class="px-6 py-2 font-bold bg-white text-blue-600 hover:bg-blue-50 active:scale-95 rounded-lg shadow-md transition-all select-none [-webkit-touch-callout:none]"
        >
          {{ isTiming ? "Stop" : "Start" }}
        </button>
      </div>
    </div>
  </div>
  <div
    v-if="!isVisible"
    @dblclick="handleAnimation"
    class="inset-0 pt-[env(safe-area-inset-top)] z-10 fixed bg-black/88 backdrop-blur-sm [-webkit-mask-image:radial-gradient(circle_at_center,transparent_var(--radius),black_var(--radius))]"
    :class="isVisibleAni ? 'animate-[pageVisible_0.8s_ease-out_forwards]' : ''"
    @animationend.self="
      () => {
        isVisible = true;
      }
    "
  >
    <div
      class="absolute"
      style="
        top: env(safe-area-inset-top);
        bottom: env(safe-area-inset-bottom);
        left: env(safe-area-inset-left);
        right: env(safe-area-inset-right);
      "
    >
      <div
        v-for="(item, index) in sayings"
        :key="index"
        class="text-white absolute opacity-0"
        :class="[
          sayings.length <= 1
            ? 'animate-[textVisible_2s_ease-out_alternate_infinite]'
            : index === activeIndex
              ? 'animate-[textVisible_2s_ease-out_alternate_2_forwards]'
              : '',
        ]"
        :style="{
          left: Math.random() * 95 + '%',
          top: Math.random() * 95 + '%',
        }"
        @animationend="handleNextRandom"
      >
        {{ item }}
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onLongPress } from "@vueuse/core";
import {
  requestPermission,
  isPermissionGranted,
} from "@tauri-apps/plugin-notification";

const ensureNotificationAccess = async () => {
  const granted = await isPermissionGranted();
  if (!granted) {
    const permission = await requestPermission();
    console.log("Permission: ", permission);
  }
};

import { invoke } from "@tauri-apps/api/core";
import { computed, reactive, ref } from "vue";
const timerTriggerBtn = ref<HTMLElement | null>(null);
const [isVisible, isVisibleAni] = [ref(false), ref(false)];
isVisible.value = false;
const handleAnimation = () => {
  isVisibleAni.value = true;
};

const sayings = ref([
  "这是1个测试",
  "这是2个测试",
  "这是3个测试",
  "这是4个测试",
  "这是5个测试",
  "这是6个测试",
  "这是7个测试",
  "这是8个测试",
]);

const activeIndex = ref<number | null>(
  Math.floor(Math.random() * sayings.value.length),
);

const handleNextRandom = () => {
  const current = activeIndex.value;
  let nextIndex;

  do {
    nextIndex = Math.floor(Math.random() * sayings.value.length);
  } while (nextIndex === current);

  activeIndex.value = nextIndex;
};

type TimerUnit = "hours" | "minutes" | "seconds";
import { TimerMode } from "./bindings/TimerMode";

const timerMode = ref<TimerMode>("countDown");
const isTiming = ref<boolean>(false);

const timerData = reactive({
  hours: "0",
  minutes: "00",
  seconds: "00",
});

onLongPress(timerTriggerBtn, () => {
  timerData.hours = "0";
  timerData.minutes = "00";
  timerData.seconds = "00";
});

const handleInput = (event: Event, type: TimerUnit, max: number): void => {
  const target = event.target as HTMLInputElement;
  let val: string = target.value.replace(/\D/g, "");

  if (val !== "") {
    const num: number = parseInt(val, 10);
    if (num > max) {
      val = max.toString();
    }
  }
  timerData[type] = val;
};

const formatValue = (type: TimerUnit): void => {
  if (type === "hours") {
    if (timerData.hours === "") timerData.hours = "0";
  } else {
    timerData[type] = timerData[type].padStart(2, "0");
  }
};

const totalSeconds = computed(() => {
  return (
    parseInt(timerData.hours, 10) * 3600 +
    parseInt(timerData.minutes, 10) * 60 +
    parseInt(timerData.seconds, 10)
  );
});
const handleTimerTrigger = () => {
  if (
    !isTiming.value &&
    (timerMode.value === "countUp" ||
      (timerMode.value === "countDown" && totalSeconds.value != 0))
  ) {
    isTiming.value = true;
    invoke("start_timer", {
      baseSeconds: totalSeconds.value,
      mode: timerMode.value,
    });
  } else {
    isTiming.value = false;
    invoke("stop_timer");
  }
};

import { onMounted, onUnmounted } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

let unlistenTimerTick: UnlistenFn | null = null;
let unlistenTimerFinished: UnlistenFn | null = null;

onMounted(async () => {
  ensureNotificationAccess();
  unlistenTimerTick = await listen<{ seconds_payload: number }>(
    "timer-tick",
    (event) => {
      if (!isTiming.value) {
        return;
      }
      const total = event.payload.seconds_payload;
      timerData.hours = Math.floor(total / 3600).toString();
      timerData.minutes = Math.floor((total % 3600) / 60)
        .toString()
        .padStart(2, "0");
      timerData.seconds = Math.floor((total % 3600) % 60)
        .toString()
        .padStart(2, "0");
      console.log(total);
    },
  );
  unlistenTimerFinished = await listen<{}>("timer-finished", () => {
    isTiming.value = false;
  });
});

onUnmounted(() => {
  if (unlistenTimerTick) unlistenTimerTick();
  if (unlistenTimerFinished) unlistenTimerFinished();
  invoke("stop_timer");
});
</script>

<style>
@property --radius {
  syntax: "<percentage>";
  inherits: false;
  initial-value: 0%;
}

@keyframes pageVisible {
  from {
    --radius: 0%;
  }
  to {
    --radius: 100%;
  }
}

@keyframes textVisible {
  from {
    opacity: 0;
  }
  to {
    opacity: 100%;
  }
}
</style>
