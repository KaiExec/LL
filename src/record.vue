<template>
  <div class="container" id="foreword-container">
    <p
      class="text-center text-3xl font-bold bg-gradient-to-t from-yellow-400 to-yellow-600 bg-clip-text text-transparent"
    >
      The Letters for My Lovers💛
    </p>
  </div>
  <div
    class="fixed right-8 bottom-22 flex flex-col gap-y-2 items-center justify-center w-20 h-28"
  >
    <div class="relative">
      <button
        v-if="recordObject?.state"
        @click="
          () => recordObject?.trigger({ triggerMode: triggerModes.destroy })
        "
        class="absolute animate-rise-fade w-20 h-20 grid place-items-center"
      >
        <img src="/record/abandon.png" class="w-12 h-12" />
      </button>

      <button
        class="w-20 h-20 grid place-items-center"
        @click="
          () => {
            if (filename) {
              recordObject?.trigger({ filename: filename });
            } else {
              recordObject?.trigger();
            }
          }
        "
        ref="recordBtn"
      >
        <img
          :src="recordObject?.state ? '/record/save.png' : '/record/record.png'"
          class="w-20 h-20"
        />
      </button>
    </div>
    <input
      v-model="filename"
      type="text"
      size="10"
      placeholder="Untitled"
      class="border-4 border-yellow-100 rounded-3xl p-1 h-8 placeholder-gray-700 text-pink-200"
    />
  </div>
</template>

<script setup lang="ts">
import { ref } from "vue";
import {
  recordInterface,
  createRecorder,
  triggerModes,
} from "./components/record.ts";
const recordObject = ref<recordInterface | null>(createRecorder());
const filename = ref("");
</script>
