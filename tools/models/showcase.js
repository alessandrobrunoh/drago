import * as T from 'three'
import { OrbitControls } from 'three/addons/controls/OrbitControls.js'
import { drake } from './drake.js'
import { ember } from './ember.js'
import { hero } from './hero.js'
import { maple } from './maple.js'
import { yard } from './yard.js'
import { outskirts } from './outskirts.js'
import { BACK, Painting, SUN, look, paintAll } from './painted.js'

const renderer = new T.WebGLRenderer({ canvas: document.querySelector('canvas'), antialias: true })
renderer.setPixelRatio(Math.min(devicePixelRatio, 2))
renderer.shadowMap.enabled = true
renderer.shadowMap.type = T.PCFShadowMap
renderer.shadowMap.autoUpdate = false
const scene = new T.Scene()
scene.background = new T.Color(0x302434)
scene.fog = new T.FogExp2(scene.background, .055)
const camera = new T.OrthographicCamera(-1, 1, 1, -1, .1, 80)
const controls = new OrbitControls(camera, renderer.domElement)
controls.maxPolarAngle = Math.PI * .49
controls.enablePan = false
controls.minZoom = .5
controls.maxZoom = 5

scene.add(new T.HemisphereLight(0xffefff, 0xcb96be, 1.45))
const sun = new T.DirectionalLight(0xffdfae, 2.35)
sun.position.copy(SUN)
sun.castShadow = true
sun.shadow.mapSize.set(2048, 2048)
sun.shadow.normalBias = .008
sun.shadow.bias = -.00015
scene.add(sun)
const rim = new T.DirectionalLight(0xff9951, 2)
rim.position.copy(BACK)
scene.add(rim)

// Draw a worn foundry floor once, in world space rather than behind the camera.
function floorMap() {
  const c = document.createElement('canvas')
  c.width = c.height = 2048
  const ctx = c.getContext('2d')
  const random = T.MathUtils.seededRandom
  random(41)
  ctx.fillStyle = '#372632'
  ctx.fillRect(0, 0, c.width, c.height)
  for (let i = 0; i < 64; i++) {
    ctx.save()
    ctx.translate(i % 8 * 256, Math.floor(i / 8) * 256)
    const cut = 8 + random() * 18
    ctx.beginPath()
    for (let j = 0; j < 4; j++) {
      ctx.lineTo(cut, 3)
      ctx.lineTo(256 - cut, 3)
      ctx.translate(256, 0)
      ctx.rotate(Math.PI / 2)
    }
    ctx.closePath()
    const wash = ctx.createLinearGradient(0, 0, 100, 256)
    wash.addColorStop(0, random() < .5 ? '#85645a' : '#775b56')
    wash.addColorStop(1, '#58434a')
    ctx.fillStyle = wash
    ctx.fill()
    ctx.clip()
    ctx.lineWidth = 9
    ctx.strokeStyle = '#e5b07550'
    ctx.stroke()
    for (let j = 0; j < 900; j++) {
      ctx.fillStyle = j % 2 ? '#ffc9900a' : '#1f10210b'
      ctx.beginPath()
      ctx.ellipse(random()*256, random()*256, random()*26, random()*6, -.4, 0, Math.PI*2)
      ctx.fill()
    }
    if (i % 5 === 0) {
      ctx.lineWidth = 3
      ctx.strokeStyle = '#39233399'
      ctx.strokeRect(17, 17, 222, 222)
      for (const x of [30, 226]) for (const y of [30, 226]) {
        ctx.fillStyle = '#382831'
        ctx.fillRect(x-6, y-6, 12, 12)
        ctx.fillStyle = '#c39565'
        ctx.fillRect(x-5, y-6, 10, 4)
      }
    }
    ctx.restore()
  }
  const map = new T.CanvasTexture(c)
  map.colorSpace = T.SRGBColorSpace
  map.wrapS = map.wrapT = T.RepeatWrapping
  map.repeat.set(10, 10)
  map.anisotropy = 8
  return map
}
const floor = new T.Mesh(new T.PlaneGeometry(120, 120), new T.MeshStandardMaterial({ map: floorMap() }))
floor.rotation.set(-Math.PI/2, 0, .48)
floor.position.y = -.012
floor.name = 'slabs'
floor.receiveShadow = true
scene.add(floor)
const environment = yard()
environment.add(outskirts())
scene.add(environment)

const spider = ember()
// One for each button after the scene; the last is only in the scene.
const models = [hero(), drake(), spider, maple(37), spider.clone()]
for (const model of models) {
  model.traverse(part => {
    if (part.isMesh && !part.material.transparent) part.castShadow = part.receiveShadow = true
  })
  scene.add(model)
}
paintAll(scene)
const painting = new Painting(renderer)
const sketch = new Painting(renderer)
let rest
const poses = [[-1, .25, .75], [2.4, -.65, -1], [-3.25, -2, .95], [-5.7, -3.3, 0], [1, 2.4, -2]]
const buttons = [...document.querySelectorAll('nav button')]
const looks = document.querySelector('#looks')
const variants = [...looks.querySelectorAll('button')]
const reference = variants.pop()
const file = looks.querySelector('input')
const portrait = new T.Sprite(new T.SpriteMaterial({ toneMapped:false, depthWrite:false }))
portrait.center.set(.58, .03)
scene.add(portrait)
// `?look=0` to `?look=4` opens the page on that variant.
let mode = variants[new URLSearchParams(location.search).get('look') ?? 3] ?? variants[3]
function applyLook() {
  for (const button of [...variants, reference]) button.setAttribute('aria-pressed', button === mode)
  // The picture of reference stands in a scene that keeps the look it had.
  if (mode !== reference) look.value = variants.indexOf(mode)
  reference.hidden = selected > 1
  portrait.visible = selected < 2 && mode === reference
  portrait.position.copy(models[0].position)
  // Hide the surface but keep the depth-only shadow pass.
  models[0].traverse(part => {
    if (!part.isMesh) return
    part.material.colorWrite = !portrait.visible
    part.material.depthWrite = !portrait.visible && !part.material.transparent
  })
  models[0].visible = selected < 2
  renderer.shadowMap.needsUpdate = true
}
function choose(button) {
  mode = button
  applyLook()
  render()
}
for (const button of variants) button.onclick = () => choose(button)
reference.onclick = () => portrait.material.map ? choose(reference) : file.click()
file.onchange = async () => {
  const image = file.files[0]
  if (!image) return
  const url = URL.createObjectURL(image)
  try {
    const map = await new T.TextureLoader().loadAsync(url)
    map.colorSpace = T.SRGBColorSpace
    portrait.material.map?.dispose()
    portrait.material.map = map
    portrait.material.needsUpdate = true
    portrait.scale.set(2 * map.image.width / map.image.height, 2, 1)
    reference.textContent = 'Reference'
    choose(reference)
  } catch {
    reference.textContent = 'Riprova PNG'
  } finally {
    URL.revokeObjectURL(url)
    file.value = ''
  }
}
let selected
function render() {
  // The strokes would smear the picture of reference.
  const brush = rest ? sketch : painting
  if (look.value >= 3 && !portrait.visible) brush.render(scene, camera)
  else renderer.render(scene, camera)
}
function resize() {
  renderer.setSize(innerWidth, innerHeight)
  painting.setSize(innerWidth, innerHeight, renderer.getPixelRatio())
  sketch.setSize(innerWidth, innerHeight, 1)
  const aspect = innerWidth / innerHeight
  const [height, width] = [[12, 17], [3, 3.4], [4.5, 6], [2, 2.6], [6.4, 6.6]][selected]
  const half = Math.max(height, width/aspect) / 2
  Object.assign(camera, { left: -half*aspect, right: half*aspect, top: half, bottom: -half })
  camera.updateProjectionMatrix()
  render()
}
function show(index) {
  selected = index
  environment.visible = index === 0
  floor.visible = !environment.visible
  buttons.forEach((b, i) => b.setAttribute('aria-pressed', i === index))
  models.forEach((model, i) => {
    model.visible = !index || index === i+1
    const [x, z, angle] = poses[i]
    model.position.set(index ? 0 : x, 0, index ? 0 : z)
    model.rotation.y = index ? [0, .12, -.94, -.48, 0][index] : angle
  })
  const range = [12, 2, 3.5, 2, 4.5][index]
  applyLook()
  Object.assign(sun.shadow.camera, { left:-range, right:range, top:range, bottom:-range })
  sun.shadow.camera.updateProjectionMatrix()
  renderer.shadowMap.needsUpdate = true
  controls.target.set(0, [.4, .95, .7, .35, 2][index], 0)
  camera.position.set(0, index ? 3 : 7, index ? 7 : 8)
  camera.zoom = 1
  scene.fog.density = index ? .026 : .018
  controls.update()
  resize()
}
buttons.forEach((button, i) => button.onclick = () => show(i))
document.querySelector('#reset').onclick = () => show(selected)
show(buttons[location.hash.slice(1)] ? Number(location.hash.slice(1)) : 0)
document.querySelector('[role=status]').remove()
// The strokes cost too much on a dense screen to follow the hand: coarser while it moves, whole when it stops.
controls.addEventListener('change', () => {
  if (look.value >= 3 && renderer.getPixelRatio() > 1) {
    clearTimeout(rest)
    rest = setTimeout(() => {
      rest = undefined
      render()
    }, 200)
  }
  render()
})
window.addEventListener('resize', resize)
