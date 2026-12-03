<script lang="ts">
  let { children } = $props();
</script>

<div class="flex justify-center items-center h-screen bg-gray-100">
  <div class="flex flex-col gap-4 p-6 md:p-10 shadow w-max h-max rounded bg-gray-50">
    <div class="flex flex-1 items-center justify-center">
      <div class="w-md">
        {@render children()}
      </div>
    </div>
  </div>
</div>
