//! 操作码表 —— 逐条来自 EDIFIER Connect 8.5.3 的 `CommandIndex.java`。
//!
//! 生成方式：解析 `CommandIndex.java` 的 `public static final int <name> = <dec>;`。
//! **注意**：本协议里同值不同名、同名不同值都是固有现象（不同产品族复用 opcode，
//! 靠 v2 帧的 appCode 与载荷首字节区分），因此这里只做「名字→值」的忠实转录，
//! 不代表语义唯一。语义请以 `docs/PROTOCOL_PAYLOADS_8.5.3.md` 为准。
#![allow(dead_code)]

pub const A2DP_QUERY: u8 = 0xC3; // 195
pub const ADD_BLUETOOTH_PAIR_LOG_BLOCKLIST: u8 = 0x4B; // 75
pub const AI_CHAT: u8 = 0x1A; // 26
pub const AIR_LEAK_DETECTION_FINISH: u8 = 0x64; // 100
pub const AIR_LEAK_DETECTION_START: u8 = 0x63; // 99
pub const AMB_DATA_TRANSFER_FINISH: u8 = 0x7B; // 123
pub const AMB_DATA_TRANSFER_PROCESS: u8 = 0x7A; // 122
pub const AMB_DATA_TRANSFER_START: u8 = 0x79; // 121
pub const AMBIENT_LIGHT_QUERY: u8 = 0x6A; // 106
pub const AMBIENT_LIGHT_RESET: u8 = 0x72; // 114
pub const AMBIENT_LIGHT_SET: u8 = 0x6B; // 107
pub const AMBIENT_LIGHT_TIME_OFF_QUERY: u8 = 0x69; // 105
pub const AMBIENT_LIGHT_TIME_OFF_SET: u8 = 0x70; // 112
pub const ANC_QUERY: u8 = 0xCC; // 204
pub const ANC_SET: u8 = 0xC1; // 193
pub const APP_SHOCK_SET: u8 = 0xDA; // 218
pub const ASSIST_ANTI_HOWLING_DISABLE: u8 = 0x30; // 48
pub const ASSIST_ANTI_HOWLING_ENABLE: u8 = 0x29; // 41
pub const ASSIST_ANTI_HOWLING_STATE_QUERY: u8 = 0x28; // 40
pub const ASSIST_EQ_HEARING_TEST_END: u8 = 0x25; // 37
pub const ASSIST_EQ_HEARING_TEST_START: u8 = 0x24; // 36
pub const ASSIST_EQ_NAME_QUERY: u8 = 0x23; // 35
pub const ASSIST_EQ_QUERY: u8 = 0x20; // 32
pub const ASSIST_EQ_SAVE: u8 = 0x22; // 34
pub const ASSIST_EQ_SET: u8 = 0x21; // 33
pub const AUTO_SHUTDOWN_WITHOUT_AUDIO_QUERY: u8 = 0xD7; // 215
pub const AUTO_SHUTDOWN_WITHOUT_AUDIO_SET: u8 = 0xD6; // 214
pub const AVRCP_SET: u8 = 0xC2; // 194
pub const BASS_SOUND_LEVEL_QUERY: u8 = 0xBE; // 190
pub const BASS_SOUND_LEVEL_SET: u8 = 0xBF; // 191
pub const BATTERY_QUERY: u8 = 0xD0; // 208
pub const BEEP_LEVEL_QUERY: u8 = 0x05; // 5
pub const BEEP_LEVEL_SET: u8 = 0x06; // 6
pub const BEEP_QUERY: u8 = 0x6E; // 110
pub const BEEP_RESET: u8 = 0x71; // 113
pub const BEEP_SET: u8 = 0x6F; // 111
pub const BEEP_STATE_QUERY: u8 = 0xF9; // 249
pub const BEEP_STATE_SET: u8 = 0xFA; // 250
pub const BLOOD_OXYGEN_QUERY: u8 = 0xE2; // 226
pub const BLOOD_OXYGEN_STATE_SET: u8 = 0xE1; // 225
pub const BLUETOOTH_PAIR_LOG: u8 = 0xAD; // 173
pub const BOX_DATA_GET: u8 = 0x19; // 25
pub const CHECK_HEART_RATE: u8 = 0xF5; // 245
pub const CLEAR_PAIRING_RECORD: u8 = 0xC7; // 199
pub const CMEI_QUERY: u8 = 0x3A; // 58
pub const CONNECT_BLUETOOTH_BY_MAC: u8 = 0xAE; // 174
pub const CUSTOM_EQ_NAME_SET: u8 = 0x47; // 71
pub const CUSTOM_EQ_QUERY: u8 = 0x43; // 67
pub const CUSTOM_EQ_RESET: u8 = 0x45; // 69
pub const CUSTOM_EQ_SET: u8 = 0x44; // 68
pub const CUSTOM_EQ_SWITCH: u8 = 0x46; // 70
pub const CUSTOM_LIGHT_QUERY: u8 = 0x78; // 120
pub const D2DP_VOLUME_QUERY: u8 = 0xC5; // 197
pub const DELETE_BLUETOOTH_PAIR_LOG_BLOCKLIST: u8 = 0x4C; // 76
pub const DELETE_LOG_BY_MAC: u8 = 0xB0; // 176
pub const DENOISE_MODE_QUERY: u8 = 0x7F; // 127
pub const DENOISE_MODE_SET: u8 = 0x83; // 131
pub const DETECT_FIT_OF_HEADSET_FINISH: u8 = 0x27; // 39
pub const DETECT_FIT_OF_HEADSET_START: u8 = 0x26; // 38
pub const DEVICE_EXCEPTION: u8 = 0x16; // 22
pub const DEVICE_FUNCTION_QUERY: u8 = 0xD8; // 216
pub const DEVICE_RESET: u8 = 0x07; // 7
pub const DEVICE_STATE_QUERY: u8 = 0xF2; // 242
pub const DEVICE_VOLUME_QUERY: u8 = 0x66; // 102
pub const DEVICE_VOLUME_SET: u8 = 0x67; // 103
pub const DISCONNECT_A2DP: u8 = 0xCD; // 205
pub const DISCONNECT_BLUETOOTH_BY_MAC: u8 = 0xAF; // 175
pub const DOLBY_QUERY: u8 = 0x11; // 17
pub const DOLBY_SET: u8 = 0x12; // 18
pub const DONGLE_BIND: u8 = 0xBD; // 189
pub const EAR_RETURN_VOLUME_GET: u8 = 0x4D; // 77
pub const EAR_RETURN_VOLUME_SET: u8 = 0x4E; // 78
pub const EARMUFFS_QUERY: u8 = 0x5A; // 90
pub const EARMUFFS_SET: u8 = 0x5B; // 91
pub const EQ_CALIBRATION: u8 = 0x3E; // 62
pub const EQ_QUERY: u8 = 0xD5; // 213
pub const EQ_SET: u8 = 0xC4; // 196
pub const FAST_CHARGING_SET: u8 = 0x7E; // 126
pub const FM_CHANNEL_QUERY: u8 = 0xA2; // 162
pub const FM_COLLECT_LIST_QUERY: u8 = 0xA3; // 163
pub const FM_COLLECT_LIST_SET: u8 = 0xA4; // 164
pub const FM_STATUS_QUERY: u8 = 0xA0; // 160
pub const FM_STATUS_SET: u8 = 0xA1; // 161
pub const GAME_STATE_QUERY: u8 = 0x08; // 8
pub const GAME_STATE_SET: u8 = 0x09; // 9
pub const HEAD_CALIBRATION: u8 = 0x8D; // 141
pub const HEAD_TRACK_SET: u8 = 0x8E; // 142
pub const HEALTHY_TIP_QUERY: u8 = 0xAB; // 171
pub const HEALTHY_TIP_SET: u8 = 0xAC; // 172
pub const HEARING_PROTECTION_QUERY: u8 = 0x73; // 115
pub const HEARING_PROTECTION_SET: u8 = 0x74; // 116
pub const HEART_RATE_QUERY: u8 = 0xF6; // 246
pub const HEART_RATE_STATE_SET: u8 = 0xF5; // 245
pub const IN_EAR_DETECTION_STATE_QUERY: u8 = 0xFB; // 251
pub const IN_EAR_DETECTION_STATE_SET: u8 = 0xFC; // 252
pub const INPUT_SOURCE_QUERY: u8 = 0x61; // 97
pub const INPUT_SOURCE_SET: u8 = 0x62; // 98
pub const LDAC_STATE_QUERY: u8 = 0x48; // 72
pub const LDAC_STATE_SET: u8 = 0x49; // 73
pub const LEARNING_REPORT_STATISTICS_FUNC: u8 = 0x04; // 4
pub const LED_STATE_QUERY: u8 = 0xF7; // 247
pub const LED_STATE_SET: u8 = 0xF8; // 248
pub const LHDC_SATE_SET: u8 = 0x38; // 56
pub const LHDC_STATE_QUERY: u8 = 0x37; // 55
pub const LIGHT_COLOR_QUERY: u8 = 0x5F; // 95
pub const LIGHT_COLOR_SET: u8 = 0x60; // 96
pub const LINKAGE_POWER_QUERY: u8 = 0x2C; // 44
pub const LINKAGE_POWER_SET: u8 = 0x2D; // 45
pub const LONG_SOUND_QUERY: u8 = 0x06; // 6
pub const LONG_SOUND_SET: u8 = 0x07; // 7
pub const MAC_QUERY: u8 = 0xC8; // 200
pub const MIC_DATA_QUERY: u8 = 0xEC; // 236
pub const MIC_DATA_SET: u8 = 0xED; // 237
pub const MIC_QUERY: u8 = 0xB3; // 179
pub const MIC_SENSITIVITY_QUERY: u8 = 0x04; // 4
pub const MIC_SENSITIVITY_SET: u8 = 0x05; // 5
pub const MIC_SET: u8 = 0xB4; // 180
pub const NAME_QUERY: u8 = 0xC9; // 201
pub const NAME_SET: u8 = 0xCA; // 202
pub const NIGHT_RUN_LIGHT_QUERY: u8 = 0x8F; // 143
pub const NIGHT_RUN_LIGHT_SET: u8 = 0x90; // 144
pub const ONE_TO_TWO_QUERY: u8 = 0x7C; // 124
pub const ONE_TO_TWO_SET: u8 = 0x7D; // 125
pub const OTA_3: u8 = 0xE5; // 229
pub const OTA_READY: u8 = 0x10; // 16
pub const OTA_START_MASTER: u8 = 0x11; // 17
pub const OTA_START_SUB: u8 = 0x12; // 18
pub const PHONE_AUDIO_DECODING_QUERY: u8 = 0x68; // 104
pub const PIXEL_SCREEN_QUERY: u8 = 0xEE; // 238
pub const PIXEL_SCREEN_SET: u8 = 0xEF; // 239
pub const PIXEL_SCREEN_TRANSFER: u8 = 0x17; // 23
pub const PLAY_INFO_SET: u8 = 0x50; // 80
pub const POWER_ON_VOL_MEMORY_GET: u8 = 0x1B; // 27
pub const POWER_ON_VOL_MEMORY_SET: u8 = 0x1C; // 28
pub const QUERY_BLUETOOTH_PAIR_LOG_BLOCKLIST: u8 = 0x4A; // 74
pub const QUERY_HD_AUDIO_CODEC: u8 = 0x91; // 145
pub const REPAIR: u8 = 0xCF; // 207
pub const REPORT_HEART_RATE: u8 = 0xF6; // 246
pub const SAVING_MODE_QUERY: u8 = 0xB1; // 177
pub const SAVING_MODE_SET: u8 = 0xB2; // 178
pub const SET_HD_AUDIO_CODEC: u8 = 0x92; // 146
pub const SEVEN_SENSING_ANC_STATE_QUERY: u8 = 0x39; // 57
pub const SEVEN_SENSING_ANC_STATE_SET: u8 = 0x40; // 64
pub const SEVEN_SENSING_MODEL_QUERY: u8 = 0x33; // 51
pub const SEVEN_SENSING_MODEL_SET: u8 = 0x34; // 52
pub const SEVEN_SENSING_NR_QUERY: u8 = 0x41; // 65
pub const SEVEN_SENSING_NR_SET: u8 = 0x42; // 66
pub const SEVEN_SENSING_TRANSLUCENT_QUERY: u8 = 0x31; // 49
pub const SEVEN_SENSING_TRANSLUCENT_SET: u8 = 0x32; // 50
pub const SEVEN_SENSING_WDRC_QUERY: u8 = 0x35; // 53
pub const SEVEN_SENSING_WDRC_SET: u8 = 0x36; // 54
pub const SHAKE_SET: u8 = 0xD9; // 217
pub const SHUTDOWN: u8 = 0xCE; // 206
pub const SINGER_NAME_QUERY: u8 = 0x02; // 2
pub const SMART_LIGHT_QUERY: u8 = 0x84; // 132
pub const SMART_LIGHT_SET: u8 = 0x85; // 133
pub const SMART_NO_TAKE_OFF_GET: u8 = 0xE9; // 233
pub const SMART_NO_TAKE_OFF_SET: u8 = 0xEA; // 234
pub const SONG_NAME_QUERY: u8 = 0x01; // 1
pub const SOUND_ADAPTIVE_QUERY: u8 = 0xB7; // 183
pub const SOUND_ADAPTIVE_SET: u8 = 0xB8; // 184
pub const SOUND_PICKUP_INFO_QUERY: u8 = 0x9A; // 154
pub const SOUND_PICKUP_QUERY: u8 = 0x98; // 152
pub const SOUND_PICKUP_RESET: u8 = 0x9C; // 156
pub const SOUND_PICKUP_SET: u8 = 0x9B; // 155
pub const SOUND_PICKUP_STATUS_SET: u8 = 0x99; // 153
pub const SOUND_SETTING_QUERY: u8 = 0xBB; // 187
pub const SOUND_SETTING_SET: u8 = 0xBC; // 188
pub const SPORT_AI_COACH: u8 = 0x3B; // 59
pub const STEP_COUNT_QUERY: u8 = 0xF4; // 244
pub const STEP_COUNT_START: u8 = 0xF3; // 243
pub const STUDY_MODE_QUERY: u8 = 0x81; // 129
pub const STUDY_MODE_SET: u8 = 0x82; // 130
pub const SUB_OUT_QUERY: u8 = 0x13; // 19
pub const SUB_OUT_SET: u8 = 0x14; // 20
pub const TAP_QUERY: u8 = 0xF0; // 240
pub const TAP_SENSITIVITY_QUERY: u8 = 0xFD; // 253
pub const TAP_SENSITIVITY_SET: u8 = 0xFE; // 254
pub const TAP_SET: u8 = 0xF1; // 241
pub const TEXT_TRANSFER_GET: u8 = 0xE7; // 231
pub const TEXT_TRANSFER_SET: u8 = 0xE8; // 232
pub const TF_PLAY_MODE_GET: u8 = 0x1D; // 29
pub const TF_PLAY_MODE_SET: u8 = 0x1E; // 30
pub const TIME_CALIBRATION_SET: u8 = 0x77; // 119
pub const TIME_OFF_CANCEL: u8 = 0xD2; // 210
pub const TIME_OFF_QUERY: u8 = 0xD3; // 211
pub const TIME_OFF_SET: u8 = 0xD1; // 209
pub const TIP_BEEP_QUERY: u8 = 0x86; // 134
pub const TIP_BEEP_SET: u8 = 0x87; // 135
pub const TIP_BEEP_STARTUP_TRANSFER_FINISH: u8 = 0x8A; // 138
pub const TIP_BEEP_STARTUP_TRANSFER_PROCESS: u8 = 0x89; // 137
pub const TIP_BEEP_STARTUP_TRANSFER_START: u8 = 0x88; // 136
pub const TIPS_EQ_QUERY: u8 = 0xE5; // 229
pub const TIPS_EQ_SET: u8 = 0xE6; // 230
pub const TRANSLATE_CHAT: u8 = 0x18; // 24
pub const USB_DEVICE_FUNCTION_QUERY: u8 = 0x65; // 101
pub const VERSION_QUERY: u8 = 0xC6; // 198
pub const VOICE_CHIP_GAIN_QUERY: u8 = 0xDB; // 219
pub const VOICE_CHIP_GAIN_SET: u8 = 0xDC; // 220
pub const VOICE_CONTROL_QUERY: u8 = 0x03; // 3
pub const VOICE_CONTROL_SET: u8 = 0x04; // 4
pub const WIND_NOISE_AND_AIR_LEAKAGE_HANDLE: u8 = 0x5E; // 94
pub const WIND_NOISE_STATE_QUERY: u8 = 0x5C; // 92
pub const WIND_NOISE_STATE_SET: u8 = 0x5D; // 93
pub const WIRED_HEADSET_QUERY: u8 = 0xC0; // 192

/// 全表快照：用于日志与「这个 opcode 叫什么」。
pub const ALL: &[(&str, u8)] = &[
    ("song_name_query", 0x01),
    ("singer_name_query", 0x02),
    ("voice_control_query", 0x03),
    ("learning_report_statistics_func", 0x04),
    ("mic_sensitivity_query", 0x04),
    ("voice_control_set", 0x04),
    ("beep_level_query", 0x05),
    ("mic_sensitivity_set", 0x05),
    ("beep_level_set", 0x06),
    ("long_sound_query", 0x06),
    ("device_reset", 0x07),
    ("long_sound_set", 0x07),
    ("game_state_query", 0x08),
    ("game_state_set", 0x09),
    ("ota_ready", 0x10),
    ("dolby_query", 0x11),
    ("ota_start_master", 0x11),
    ("dolby_set", 0x12),
    ("ota_start_sub", 0x12),
    ("sub_out_query", 0x13),
    ("sub_out_set", 0x14),
    ("device_exception", 0x16),
    ("pixel_screen_transfer", 0x17),
    ("translate_chat", 0x18),
    ("box_data_get", 0x19),
    ("ai_chat", 0x1A),
    ("power_on_vol_memory_get", 0x1B),
    ("power_on_vol_memory_set", 0x1C),
    ("tf_play_mode_get", 0x1D),
    ("tf_play_mode_set", 0x1E),
    ("assist_eq_query", 0x20),
    ("assist_eq_set", 0x21),
    ("assist_eq_save", 0x22),
    ("assist_eq_name_query", 0x23),
    ("assist_eq_hearing_test_start", 0x24),
    ("assist_eq_hearing_test_end", 0x25),
    ("detect_fit_of_headset_start", 0x26),
    ("detect_fit_of_headset_finish", 0x27),
    ("assist_anti_howling_state_query", 0x28),
    ("assist_anti_howling_enable", 0x29),
    ("linkage_power_query", 0x2C),
    ("linkage_power_set", 0x2D),
    ("assist_anti_howling_disable", 0x30),
    ("seven_sensing_translucent_query", 0x31),
    ("seven_sensing_translucent_set", 0x32),
    ("seven_sensing_model_query", 0x33),
    ("seven_sensing_model_set", 0x34),
    ("seven_sensing_wdrc_query", 0x35),
    ("seven_sensing_wdrc_set", 0x36),
    ("lhdc_state_query", 0x37),
    ("lhdc_sate_set", 0x38),
    ("seven_sensing_anc_state_query", 0x39),
    ("cmei_query", 0x3A),
    ("sport_ai_coach", 0x3B),
    ("eq_calibration", 0x3E),
    ("seven_sensing_anc_state_set", 0x40),
    ("seven_sensing_nr_query", 0x41),
    ("seven_sensing_nr_set", 0x42),
    ("custom_eq_query", 0x43),
    ("custom_eq_set", 0x44),
    ("custom_eq_reset", 0x45),
    ("custom_eq_switch", 0x46),
    ("custom_eq_name_set", 0x47),
    ("ldac_state_query", 0x48),
    ("ldac_state_set", 0x49),
    ("query_bluetooth_pair_log_blocklist", 0x4A),
    ("add_bluetooth_pair_log_blocklist", 0x4B),
    ("delete_bluetooth_pair_log_blocklist", 0x4C),
    ("ear_return_volume_get", 0x4D),
    ("ear_return_volume_set", 0x4E),
    ("play_info_set", 0x50),
    ("earmuffs_query", 0x5A),
    ("earmuffs_set", 0x5B),
    ("wind_noise_state_query", 0x5C),
    ("wind_noise_state_set", 0x5D),
    ("wind_noise_and_air_leakage_handle", 0x5E),
    ("light_color_query", 0x5F),
    ("light_color_set", 0x60),
    ("input_source_query", 0x61),
    ("input_source_set", 0x62),
    ("air_leak_detection_start", 0x63),
    ("air_leak_detection_finish", 0x64),
    ("usb_device_function_query", 0x65),
    ("device_volume_query", 0x66),
    ("device_volume_set", 0x67),
    ("phone_audio_decoding_query", 0x68),
    ("ambient_light_time_off_query", 0x69),
    ("ambient_light_query", 0x6A),
    ("ambient_light_set", 0x6B),
    ("beep_query", 0x6E),
    ("beep_set", 0x6F),
    ("ambient_light_time_off_set", 0x70),
    ("beep_reset", 0x71),
    ("ambient_light_reset", 0x72),
    ("hearing_protection_query", 0x73),
    ("hearing_protection_set", 0x74),
    ("time_calibration_set", 0x77),
    ("custom_light_query", 0x78),
    ("amb_data_transfer_start", 0x79),
    ("amb_data_transfer_process", 0x7A),
    ("amb_data_transfer_finish", 0x7B),
    ("one_to_two_query", 0x7C),
    ("one_to_two_set", 0x7D),
    ("fast_charging_set", 0x7E),
    ("denoise_mode_query", 0x7F),
    ("study_mode_query", 0x81),
    ("study_mode_set", 0x82),
    ("denoise_mode_set", 0x83),
    ("smart_light_query", 0x84),
    ("smart_light_set", 0x85),
    ("tip_beep_query", 0x86),
    ("tip_beep_set", 0x87),
    ("tip_beep_startup_transfer_start", 0x88),
    ("tip_beep_startup_transfer_process", 0x89),
    ("tip_beep_startup_transfer_finish", 0x8A),
    ("head_calibration", 0x8D),
    ("head_track_set", 0x8E),
    ("night_run_light_query", 0x8F),
    ("night_run_light_set", 0x90),
    ("query_hd_audio_codec", 0x91),
    ("set_hd_audio_codec", 0x92),
    ("sound_pickup_query", 0x98),
    ("sound_pickup_status_set", 0x99),
    ("sound_pickup_info_query", 0x9A),
    ("sound_pickup_set", 0x9B),
    ("sound_pickup_reset", 0x9C),
    ("fm_status_query", 0xA0),
    ("fm_status_set", 0xA1),
    ("fm_channel_query", 0xA2),
    ("fm_collect_list_query", 0xA3),
    ("fm_collect_list_set", 0xA4),
    ("healthy_tip_query", 0xAB),
    ("healthy_tip_set", 0xAC),
    ("bluetooth_pair_log", 0xAD),
    ("connect_bluetooth_by_mac", 0xAE),
    ("disconnect_bluetooth_by_mac", 0xAF),
    ("delete_log_by_mac", 0xB0),
    ("saving_mode_query", 0xB1),
    ("saving_mode_set", 0xB2),
    ("mic_query", 0xB3),
    ("mic_set", 0xB4),
    ("sound_adaptive_query", 0xB7),
    ("sound_adaptive_set", 0xB8),
    ("sound_setting_query", 0xBB),
    ("sound_setting_set", 0xBC),
    ("dongle_bind", 0xBD),
    ("bass_sound_level_query", 0xBE),
    ("bass_sound_level_set", 0xBF),
    ("wired_headset_query", 0xC0),
    ("anc_set", 0xC1),
    ("avrcp_set", 0xC2),
    ("a2dp_query", 0xC3),
    ("eq_set", 0xC4),
    ("d2dp_volume_query", 0xC5),
    ("version_query", 0xC6),
    ("clear_pairing_record", 0xC7),
    ("mac_query", 0xC8),
    ("name_query", 0xC9),
    ("name_set", 0xCA),
    ("anc_query", 0xCC),
    ("disconnect_a2dp", 0xCD),
    ("shutdown", 0xCE),
    ("repair", 0xCF),
    ("battery_query", 0xD0),
    ("time_off_set", 0xD1),
    ("time_off_cancel", 0xD2),
    ("time_off_query", 0xD3),
    ("eq_query", 0xD5),
    ("auto_shutdown_without_audio_set", 0xD6),
    ("auto_shutdown_without_audio_query", 0xD7),
    ("device_function_query", 0xD8),
    ("shake_set", 0xD9),
    ("app_shock_set", 0xDA),
    ("voice_chip_gain_query", 0xDB),
    ("voice_chip_gain_set", 0xDC),
    ("blood_oxygen_state_set", 0xE1),
    ("blood_oxygen_query", 0xE2),
    ("ota_3", 0xE5),
    ("tips_eq_query", 0xE5),
    ("tips_eq_set", 0xE6),
    ("text_transfer_get", 0xE7),
    ("text_transfer_set", 0xE8),
    ("smart_no_take_off_get", 0xE9),
    ("smart_no_take_off_set", 0xEA),
    ("mic_data_query", 0xEC),
    ("mic_data_set", 0xED),
    ("pixel_screen_query", 0xEE),
    ("pixel_screen_set", 0xEF),
    ("tap_query", 0xF0),
    ("tap_set", 0xF1),
    ("device_state_query", 0xF2),
    ("step_count_start", 0xF3),
    ("step_count_query", 0xF4),
    ("check_heart_rate", 0xF5),
    ("heart_rate_state_set", 0xF5),
    ("heart_rate_query", 0xF6),
    ("report_heart_rate", 0xF6),
    ("led_state_query", 0xF7),
    ("led_state_set", 0xF8),
    ("beep_state_query", 0xF9),
    ("beep_state_set", 0xFA),
    ("in_ear_detection_state_query", 0xFB),
    ("in_ear_detection_state_set", 0xFC),
    ("tap_sensitivity_query", 0xFD),
    ("tap_sensitivity_set", 0xFE),
];

/// 该操作码在表内登记过的名字（可能多个）。
pub fn names_of(op: u8) -> impl Iterator<Item = &'static str> {
    ALL.iter().filter(move |(_, v)| *v == op).map(|(n, _)| *n)
}

