<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount } from 'vue';
import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
const container = ref<HTMLDivElement | null>(null);
const scene = new THREE.Scene();
const camera = new THREE.PerspectiveCamera( 75, window.innerWidth / window.innerHeight, 0.1, 1000 );
const renderer = new THREE.WebGLRenderer();
const earthGeometry = new THREE.SphereGeometry( 1, 64, 64 );
const material = new THREE.MeshStandardMaterial( { color: 0x2266cc } );
const sphere = new THREE.Mesh( earthGeometry, material );
const light = new THREE.DirectionalLight(0xffffff, 1);
const group = new THREE.Group();
const EARTH_RADIUS_KM = 6378.137;
let controls: OrbitControls | null = null;
scene.background = new THREE.Color('black');
light.position.set(5, 3, 5);
group.rotation.x = -Math.PI / 2;

interface TrajectoryPoint {
    timestamp: string
    position_km: [number, number, number]
}

interface TrajectoryResponse {
    noradId: number
    trajectory_points: TrajectoryPoint[]
    frame: string
}

async function loadTrajectory(noradId: number) {
    const response = await fetch(`/api/satellites/${noradId}/trajectory`);

    if (!response.ok) {
        throw new Error("HTTP response not ok for trajectory data: " + response.status);
    }
    const trajectoryResponse = (await response.json()) as TrajectoryResponse

    if (trajectoryResponse.frame != "TEME") {
        throw new Error(`trajectory endpoint for ${noradId} did not return TEME frames`);
    }

    const points = trajectoryResponse.trajectory_points.map(
        ({ position_km: [x, y, z] }) => 
        new THREE.Vector3(
            x / EARTH_RADIUS_KM,
            y / EARTH_RADIUS_KM,
            z / EARTH_RADIUS_KM
        )
    )

    // add orbit line
    const geometry = new THREE.BufferGeometry().setFromPoints(points);
    const material = new THREE.LineBasicMaterial({ color: 0xffffff });
    const line = new THREE.Line(geometry, material);
    group.add(line);

    // add ISS
    const issGeometry = new THREE.SphereGeometry(0.02, 64, 64);
    const issMaterial = new THREE.MeshBasicMaterial({ color: 0xff920a });
    const iss = new THREE.Mesh(issGeometry, issMaterial);
    const first = points[0];
    if (!first) {
        throw new Error('Trajectory response had no points');
    }
    iss.position.copy(first);
    group.add(iss);

    return line;

}

onMounted(() => {
    if (!container.value) return;
    console.log(container.value.clientWidth, container.value.clientHeight);

    controls = new OrbitControls( camera, renderer.domElement );
    controls.enableDamping = true;
    scene.add( group );
    group.add( sphere );
    scene.add( light );
    camera.position.z = 3;
    renderer.setSize( container.value.clientWidth, container.value.clientHeight );
    container.value.appendChild(renderer.domElement);
    renderer.setAnimationLoop(() => {
        controls?.update();
        renderer.render(scene, camera);
    });

    loadTrajectory(25544).catch(console.error);
});

onBeforeUnmount(() => {
    renderer.setAnimationLoop(null);
    controls?.dispose();
    earthGeometry?.dispose();
    material?.dispose();
    renderer?.dispose();
});

</script>

<template>
  <div ref="container" class="orbit-view"></div>
</template>

<style scoped>
.orbit-view { width: 100%; height: 100vh; }
</style>
