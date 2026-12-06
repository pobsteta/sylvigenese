// Copié de « Godot Procedural Forest Demo » de GamesNotDeveloped (https://github.com/GamesNotDeveloped/godot-forest-demo),
// fichier materials/tree_wind.gdshader, commit 623212f. Licence du dépôt : CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/).
// Code de la démo (CC BY 4.0).
// MODIFIÉ pour sylvigenese (mission 110, textures d'illustration ; la mission 109 l'avait copié sans modification) :
// - projection triplanaire en coordonnées du monde (use_triplanar, triplanar_scale, triplanar_sharpness) : les .glb n'ont pas de
//   coordonnées de texture ; la position et la normale sont prises AVANT le vent, la texture ne glisse pas sur l'écorce ;
// - normale de l'écorce en triplanaire (mélange « whiteout », normale du monde réécrite dans NORMAL) au lieu de NORMAL_MAP, qui
//   demande des tangentes que les .glb n'ont pas ; la normale du monde passe par la transposée inverse de MODEL_MATRIX
//   (échelle des instances non uniforme) ;
// - texture des cartes de feuillage et des plans de la croix du LOD2 lue par UV (calculées par la vue d'après la géométrie,
//   tree_textures.gd) ;
// - houppier plein et croix du LOD2 (fill_transparent) : les vides de la texture du feuillage prennent la couleur de l'essence et
//   rien n'est découpé (sinon le houppier d'un modèle générique deviendrait presque transparent) ;
// - modulation par la couleur de l'essence (tint_share : part de albedo_color mêlée à la texture) ; sans texture
//   (use_albedo_texture = false), la couleur reste albedo_color, comme en mission 109.
// Le vent (vertex) est celui de la démo, inchangé. Réglages dans config.yml (viewer.wind, viewer.wood, viewer.foliage).
// Attribution et provenance : viewer-massif/CREDITS.md (mission 109).

shader_type spatial;
render_mode blend_mix, depth_prepass_alpha, cull_disabled, diffuse_burley, specular_schlick_ggx;

global uniform vec2 gnd_wind_direction;
global uniform float gnd_wind_speed;
global uniform float gnd_wind_strength;

uniform sampler2D albedo_texture : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform bool use_albedo_texture = true;
uniform vec4 albedo_color : source_color = vec4(1.0);
uniform float tint_share : hint_range(0.0, 1.0) = 0.0;
uniform bool use_triplanar = false;
uniform bool fill_transparent = false;
uniform float triplanar_scale = 1.0;
uniform float triplanar_sharpness = 4.0;

uniform bool use_normal_texture = false;
uniform sampler2D normal_texture : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform float normal_scale : hint_range(0.0, 4.0) = 1.0;

uniform bool use_roughness_texture = false;
uniform sampler2D roughness_texture : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform float roughness = 1.0;
uniform int roughness_texture_channel = 1;

uniform float metallic_specular : hint_range(0.0, 1.0) = 0.5;
uniform float alpha_scissor_threshold : hint_range(0.0, 1.0) = 0.5;
uniform vec3 backlight_color : source_color = vec3(0.0);
uniform float sss_strength : hint_range(0.0, 1.0) = 0.0;

uniform float wind_speed : hint_range(0.0, 4.0) = 1.0;
uniform float wind_strength : hint_range(0.0, 4.0) = 1.0;
uniform float trunk_strength : hint_range(0.0, 1.0) = 0.02;
uniform float branch_frequency : hint_range(0.01, 4.0) = 0.32;
uniform float detail_frequency : hint_range(0.01, 8.0) = 1.15;
uniform float height_start : hint_range(-10.0, 10.0) = 0.4;
uniform float height_end : hint_range(-10.0, 50.0) = 4.0;

varying vec3 tri_pos;
varying vec3 tri_normal;

float sample_channel(vec4 value, int channel_index) {
    if (channel_index == 0) {
        return value.r;
    }
    if (channel_index == 1) {
        return value.g;
    }
    if (channel_index == 2) {
        return value.b;
    }
    return value.a;
}

void vertex() {
    vec2 wind_dir = normalize(max(abs(gnd_wind_direction.x) + abs(gnd_wind_direction.y), 0.0001) * gnd_wind_direction);
    vec3 world_pos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
    tri_pos = world_pos / triplanar_scale;
    // normale du monde par la transposée inverse de MODEL_MATRIX : l'échelle des instances n'est pas uniforme (sxz, sy)
    tri_normal = normalize(transpose(inverse(mat3(MODEL_MATRIX))) * NORMAL);
    float height_factor = smoothstep(height_start, height_end, VERTEX.y);
    float speed = gnd_wind_speed * wind_speed;
    float strength = gnd_wind_strength * wind_strength;

    float primary = sin(dot(world_pos.xz, wind_dir * branch_frequency) + TIME * speed);
    float secondary = sin(dot(world_pos.xz, vec2(-wind_dir.y, wind_dir.x) * detail_frequency) + TIME * (speed * 1.73));
    float gust = sin(dot(world_pos.xz, vec2(0.19, 0.27)) + TIME * (speed * 0.41));
    float sway = primary + secondary * 0.35 + gust * 0.2;
    float bend = mix(trunk_strength, strength, height_factor) * sway;

    VERTEX.xz += wind_dir * bend * height_factor;
}

vec3 triplanar_weights(vec3 n) {
    vec3 w = pow(abs(n), vec3(triplanar_sharpness));
    return w / max(w.x + w.y + w.z, 0.0001);
}

vec4 triplanar_sample(sampler2D tex, vec3 p, vec3 w) {
    return texture(tex, p.zy) * w.x + texture(tex, p.xz) * w.y + texture(tex, p.xy) * w.z;
}

// normale du monde par mélange « whiteout » des trois projections (tangentes implicites des plans de projection)
vec3 triplanar_normal(vec3 p, vec3 n, vec3 w) {
    vec3 tx = texture(normal_texture, p.zy).rgb * 2.0 - 1.0;
    vec3 ty = texture(normal_texture, p.xz).rgb * 2.0 - 1.0;
    vec3 tz = texture(normal_texture, p.xy).rgb * 2.0 - 1.0;
    tx.xy *= normal_scale;
    ty.xy *= normal_scale;
    tz.xy *= normal_scale;
    vec3 nx = vec3(tx.xy + n.zy, abs(tx.z) * n.x);
    vec3 ny = vec3(ty.xy + n.xz, abs(ty.z) * n.y);
    vec3 nz = vec3(tz.xy + n.xy, abs(tz.z) * n.z);
    return normalize(nx.zyx * w.x + ny.xzy * w.y + nz.xyz * w.z);
}

void fragment() {
    vec4 base = albedo_color;
    vec3 w = triplanar_weights(tri_normal);
    if (use_albedo_texture) {
        vec4 tex = use_triplanar ? triplanar_sample(albedo_texture, tri_pos, w) : texture(albedo_texture, UV);
        base = vec4(mix(tex.rgb, albedo_color.rgb, tint_share), tex.a);
        if (fill_transparent) {
            // houppier plein (pas de cartes) : les vides de la texture prennent la couleur de l'essence, rien n'est découpé
            base = vec4(mix(albedo_color.rgb, base.rgb, tex.a), 1.0);
        }
    }

    ALBEDO = base.rgb;
    ALPHA = base.a;
    ALPHA_SCISSOR_THRESHOLD = alpha_scissor_threshold;
    SPECULAR = metallic_specular;
    ROUGHNESS = roughness;
    BACKLIGHT = backlight_color * base.a;
    SSS_STRENGTH = sss_strength;

    if (use_normal_texture) {
        if (use_triplanar) {
            NORMAL = normalize((VIEW_MATRIX * vec4(triplanar_normal(tri_pos, normalize(tri_normal), w), 0.0)).xyz);
        } else {
            NORMAL_MAP = texture(normal_texture, UV).rgb;
            NORMAL_MAP_DEPTH = normal_scale;
        }
    }

    if (use_roughness_texture) {
        vec4 roughness_sample = texture(roughness_texture, UV);
        ROUGHNESS = sample_channel(roughness_sample, roughness_texture_channel);
    }
}
