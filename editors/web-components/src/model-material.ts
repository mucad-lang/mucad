// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

import * as THREE from "three";
import { model } from "./generated/model";
import {
  GeneratedShaderMaterial,
  clipFromWorld,
  setNamedUniforms,
  setUniforms,
  uniformsGroup,
} from "./shader";

/** The camera of the model materials, which they all share. */
const cameraUniforms = uniformsGroup(model.uniformBlocks.camera);

/** The lighting of the model materials, which they all share, the default of the Bevy viewer. */
const lightingUniforms = uniformsGroup(model.uniformBlocks.lighting);
setNamedUniforms(lightingUniforms, model.uniformBlocks.lighting, model.defaults.lighting);

/** Set the camera of all model materials, e.g. in each frame after the camera is updated. */
export function updateModelCamera(camera: THREE.Camera) {
  setUniforms(cameraUniforms, model.uniformBlocks.camera, [
    ...clipFromWorld(camera).elements,
    ...camera.matrixWorldInverse.elements,
  ]);
}

/**
 * `geometry` with its positions and normals also as the attributes of the model shader, whose
 * names naga generated. Its positions and normals are world coordinates.
 */
export function modelGeometry(geometry: THREE.BufferGeometry): THREE.BufferGeometry {
  geometry.setAttribute(model.attributes.position, geometry.getAttribute("position"));
  geometry.setAttribute(model.attributes.normal, geometry.getAttribute("normal"));
  return geometry;
}

/**
 * The material of lit 3D models with the lighting of the Bevy viewer, from the WGSL shader which
 * `cargo xtask web` converts to GLSL, for geometries of {@link modelGeometry}.
 *
 * Its color is linear and blended like in Bevy, if the scene is rendered into a linear render
 * target, which is converted to sRGB afterwards, e.g. with `OutputPass`.
 */
export class ModelMaterial extends GeneratedShaderMaterial {
  /** A material of `color` with `opacity`, which is transparent below 1. */
  constructor(color: THREE.Color, opacity = 1, parameters: THREE.ShaderMaterialParameters = {}) {
    // The color of this material.
    const surface = uniformsGroup(model.uniformBlocks.surface);
    setUniforms(surface, model.uniformBlocks.surface, [color.r, color.g, color.b, opacity]);
    super(model, [cameraUniforms, lightingUniforms], [surface], {
      ...parameters,
      transparent: opacity < 1,
    });
  }
}
