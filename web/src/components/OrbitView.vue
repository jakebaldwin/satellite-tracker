<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount } from 'vue';
import * as THREE from 'three';
const container = ref<HTMLDivElement | null>(null);
const scene = new THREE.Scene();
const camera = new THREE.PerspectiveCamera( 75, window.innerWidth / window.innerHeight, 0.1, 1000 );
const renderer = new THREE.WebGLRenderer();
const geometry = new THREE.SphereGeometry( 1, 64, 64 );
const material = new THREE.MeshStandardMaterial( { color: 0x2266cc } );
const sphere = new THREE.Mesh( geometry, material );
const light = new THREE.DirectionalLight(0xffffff, 1);
scene.background = new THREE.Color('black');
light.position.set(5, 3, 5);

onMounted(() => {
    if (!container.value) return;
    console.log(container.value.clientWidth, container.value.clientHeight);
    scene.add( sphere );
    scene.add( light );
    camera.position.z = 3;
    renderer.setSize( container.value.clientWidth, container.value.clientHeight );
    container.value.appendChild(renderer.domElement);
    renderer.render(scene, camera);
});

</script>

<template>
  <div ref="container" class="orbit-view"></div>
</template>

<style scoped>
.orbit-view { width: 100%; height: 100vh; }
</style>
