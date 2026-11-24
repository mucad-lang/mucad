// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * The shaders of the µcad viewers, which `cargo xtask web` converts from WGSL to GLSL into
 * `generated`: their materials and their uniforms.
 */

import * as THREE from "three";

/** A generated shader in GLSL ES 3.00, e.g. `model` of `generated/model.ts`. */
export interface GeneratedShader {
  readonly vertexShader: string;
  readonly fragmentShader: string;
}

/**
 * The material of a generated shader with the uniforms groups of its uniform blocks: `shared`
 * ones, e.g. of the camera of all materials, and its `own` ones, which it disposes.
 */
export class GeneratedShaderMaterial extends THREE.RawShaderMaterial {
  constructor(
    shader: GeneratedShader,
    shared: THREE.UniformsGroup[],
    private own: THREE.UniformsGroup[],
    parameters: THREE.ShaderMaterialParameters = {},
  ) {
    super({
      ...parameters,
      // three.js writes the `#version` of the shader.
      glslVersion: THREE.GLSL3,
      vertexShader: shader.vertexShader,
      fragmentShader: shader.fragmentShader,
    });
    this.uniformsGroups = [...shared, ...own];
  }

  dispose() {
    for (const group of this.own) group.dispose();
    super.dispose();
  }
}

/** The matrix from world to clip coordinates of `camera`, e.g. for the camera uniforms. */
export function clipFromWorld(camera: THREE.Camera): THREE.Matrix4 {
  return new THREE.Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
}

/**
 * A uniform block of a generated shader, e.g. of `generated/grid.ts`: its name in GLSL and its
 * members with their numbers of floats in the order of their std140 layout.
 */
export type UniformBlock = {
  readonly name: string;
  readonly members: readonly (readonly [string, number])[];
};

/** The value of a uniform of `floats` floats: a number, a `Vector3`, a `Vector4` or a `Matrix4`. */
function uniformValue(floats: number): number | THREE.Vector3 | THREE.Vector4 | THREE.Matrix4 {
  switch (floats) {
    case 1:
      return 0;
    case 3:
      return new THREE.Vector3();
    case 4:
      return new THREE.Vector4();
    case 16:
      return new THREE.Matrix4();
    default:
      throw new Error(`A uniform of ${floats} floats is not supported`);
  }
}

/** The uniforms group of `block`, whose uniforms are in the order of its std140 layout. */
export function uniformsGroup(block: UniformBlock): THREE.UniformsGroup {
  const group = new THREE.UniformsGroup();
  group.setName(block.name);
  for (const [, floats] of block.members) group.add(new THREE.Uniform(uniformValue(floats)));
  return group;
}

/** Set the uniforms of `group` of `block` to `values`, the floats of its members one after another. */
export function setUniforms(
  group: THREE.UniformsGroup,
  block: UniformBlock,
  values: ArrayLike<number>,
) {
  let offset = 0;
  block.members.forEach(([, floats], index) => {
    const uniform = group.uniforms[index] as THREE.Uniform;
    if (typeof uniform.value === "number") uniform.value = values[offset];
    else uniform.value.fromArray(values, offset);
    offset += floats;
  });
}

/**
 * Set the uniforms of `group` of `block` to `values` by the names of its members, e.g. the
 * `defaults` of a generated shader, with a number or the floats of a vector or matrix each.
 */
export function setNamedUniforms(
  group: THREE.UniformsGroup,
  block: UniformBlock,
  values: Readonly<Record<string, number | readonly number[]>>,
) {
  block.members.forEach(([name], index) => {
    const value = values[name];
    if (value === undefined) throw new Error(`No value of ${name} in ${block.name}`);
    const uniform = group.uniforms[index] as THREE.Uniform;
    if (typeof uniform.value === "number") uniform.value = value;
    else uniform.value.fromArray(value);
  });
}

/** The float of `member` of `block` in `values`, the floats of its members one after another. */
export function member(block: UniformBlock, values: ArrayLike<number>, name: string): number {
  let offset = 0;
  for (const [memberName, floats] of block.members) {
    if (memberName === name) return values[offset];
    offset += floats;
  }
  throw new Error(`No member ${name} in ${block.name}`);
}
