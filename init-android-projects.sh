#!/bin/bash
# Android Camera Sharing Apps - Project Initialization Script

set -e

echo "🚀 Initializing Android Camera Sharing Projects..."

BASE_DIR="mobile-apps"

# ====================
# Camera Share A (Sender)
# ====================
echo "📱 Creating Camera Share A project structure..."

# Directories
mkdir -p $BASE_DIR/camera-share-a/android/app/src/main/kotlin/com/xdesk/camerashare/a/{ui,service,vm,model,util}
mkdir -p $BASE_DIR/camera-share-a/android/app/src/main/res/{layout,values,drawable}
mkdir -p $BASE_DIR/camera-share-a/android/app/src/test/kotlin/com/xdesk/camerashare/a/service

# Root build.gradle.kts
cat > $BASE_DIR/camera-share-a/android/build.gradle.kts << 'EOF'
plugins {
    id("com.android.application") version "8.1.0" apply false
    kotlin("android") version "1.9.0" apply false
    kotlin("plugin.compose") version "1.9.0" apply false
}

tasks.register("clean", Delete::class) {
    delete(rootProject.buildDir)
}
EOF

# settings.gradle.kts
cat > $BASE_DIR/camera-share-a/android/settings.gradle.kts << 'EOF'
pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        mavenCentral()
    }
}

rootProject.name = "CameraShareA"
include(":app")
EOF

# app/build.gradle.kts
cat > $BASE_DIR/camera-share-a/android/app/build.gradle.kts << 'EOF'
plugins {
    id("com.android.application")
    kotlin("android")
    kotlin("plugin.compose")
}

android {
    compileSdk = 34

    defaultConfig {
        applicationId = "com.xdesk.camerashare.a"
        minSdk = 29
        targetSdk = 34
        versionCode = 1
        versionName = "1.0.0"
    }

    buildFeatures {
        compose = true
    }

    composeOptions {
        kotlinCompilerExtensionVersion = "1.5.1"
    }

    packaging {
        resources {
            excludes += "/META-INF/{AL2.0,LGPL2.1}"
        }
    }

    buildTypes {
        getByName("debug") {
            isDebuggable = true
        }
        getByName("release") {
            isMinifyEnabled = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
        }
    }
}

dependencies {
    // Jetpack Compose
    implementation("androidx.compose.ui:ui:1.6.0")
    implementation("androidx.compose.material3:material3:1.1.0")
    implementation("androidx.compose.foundation:foundation:1.6.0")
    implementation("androidx.activity:activity-compose:1.8.0")

    // Lifecycle and ViewModel
    implementation("androidx.lifecycle:lifecycle-viewmodel-compose:2.6.1")
    implementation("androidx.lifecycle:lifecycle-runtime:2.6.1")

    // Camera2
    implementation("androidx.camera:camera-core:1.3.0")
    implementation("androidx.camera:camera-camera2:1.3.0")
    implementation("androidx.camera:camera-lifecycle:1.3.0")

    // WebRTC
    implementation("org.webrtc:google-webrtc:1.0.32006")

    // Network
    implementation("com.squareup.okhttp3:okhttp:4.11.0")
    implementation("com.tinder.scarlet:scarlet:0.1.12")

    // Serialization
    implementation("com.squareup.moshi:moshi-kotlin:1.15.0")

    // Logging
    implementation("com.jakewharton.timber:timber:5.1.0")

    // Testing
    testImplementation("junit:junit:4.13.2")
    androidTestImplementation("androidx.test.ext:junit:1.1.5")
    androidTestImplementation("androidx.test.espresso:espresso-core:3.5.1")
}
EOF

# AndroidManifest.xml
cat > $BASE_DIR/camera-share-a/android/app/src/main/AndroidManifest.xml << 'EOF'
<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android">

    <uses-permission android:name="android.permission.INTERNET" />
    <uses-permission android:name="android.permission.CAMERA" />
    <uses-permission android:name="android.permission.ACCESS_NETWORK_STATE" />
    <uses-permission android:name="android.permission.CHANGE_NETWORK_STATE" />

    <application
        android:allowBackup="true"
        android:debuggable="true"
        android:label="@string/app_name">

        <activity
            android:name=".MainActivity"
            android:exported="true"
            android:theme="@android:style/Theme.Material.Light.NoActionBar">
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity>

    </application>

</manifest>
EOF

# strings.xml
cat > $BASE_DIR/camera-share-a/android/app/src/main/res/values/strings.xml << 'EOF'
<?xml version="1.0" encoding="utf-8"?>
<resources>
    <string name="app_name">Camera Share A</string>
    <string name="device_list">Device List</string>
    <string name="start_sharing">Start Sharing</string>
    <string name="stop_sharing">Stop Sharing</string>
    <string name="resolution">Resolution</string>
    <string name="connecting">Connecting...</string>
    <string name="streaming">Streaming</string>
    <string name="select_device">Select Device</string>
    <string name="camera_permission_required">Camera permission required</string>
</resources>
EOF

# MainActivity.kt stub
cat > $BASE_DIR/camera-share-a/android/app/src/main/kotlin/com/xdesk/camerashare/a/MainActivity.kt << 'EOF'
package com.xdesk.camerashare.a

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            CameraShareAApp()
        }
    }
}

@Composable
fun CameraShareAApp() {
    Box(
        modifier = Modifier.fillMaxSize(),
        contentAlignment = Alignment.Center
    ) {
        Text("Camera Share A - Sender")
    }
}
EOF

# ====================
# Camera Share B (Receiver)
# ====================
echo "📱 Creating Camera Share B project structure..."

# Directories
mkdir -p $BASE_DIR/camera-share-b/android/app/src/main/kotlin/com/xdesk/camerashare/b/{ui,service,vm,model,util}
mkdir -p $BASE_DIR/camera-share-b/android/app/src/main/res/{layout,values,drawable}
mkdir -p $BASE_DIR/camera-share-b/android/app/src/test/kotlin/com/xdesk/camerashare/b/service

# Root build.gradle.kts (same as A)
cp $BASE_DIR/camera-share-a/android/build.gradle.kts $BASE_DIR/camera-share-b/android/build.gradle.kts

# settings.gradle.kts for B
cat > $BASE_DIR/camera-share-b/android/settings.gradle.kts << 'EOF'
pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        mavenCentral()
    }
}

rootProject.name = "CameraShareB"
include(":app")
EOF

# app/build.gradle.kts for B (with Xposed support)
cat > $BASE_DIR/camera-share-b/android/app/build.gradle.kts << 'EOF'
plugins {
    id("com.android.application")
    kotlin("android")
    kotlin("plugin.compose")
}

android {
    compileSdk = 34

    defaultConfig {
        applicationId = "com.xdesk.camerashare.b"
        minSdk = 29
        targetSdk = 34
        versionCode = 1
        versionName = "1.0.0"
    }

    buildFeatures {
        compose = true
    }

    composeOptions {
        kotlinCompilerExtensionVersion = "1.5.1"
    }

    packaging {
        resources {
            excludes += "/META-INF/{AL2.0,LGPL2.1}"
        }
    }

    buildTypes {
        getByName("debug") {
            isDebuggable = true
        }
        getByName("release") {
            isMinifyEnabled = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
        }
    }
}

dependencies {
    // Jetpack Compose
    implementation("androidx.compose.ui:ui:1.6.0")
    implementation("androidx.compose.material3:material3:1.1.0")
    implementation("androidx.compose.foundation:foundation:1.6.0")
    implementation("androidx.activity:activity-compose:1.8.0")

    // Lifecycle and ViewModel
    implementation("androidx.lifecycle:lifecycle-viewmodel-compose:2.6.1")
    implementation("androidx.lifecycle:lifecycle-runtime:2.6.1")

    // WebRTC
    implementation("org.webrtc:google-webrtc:1.0.32006")

    // Network
    implementation("com.squareup.okhttp3:okhttp:4.11.0")
    implementation("com.tinder.scarlet:scarlet:0.1.12")

    // Serialization
    implementation("com.squareup.moshi:moshi-kotlin:1.15.0")

    // Logging
    implementation("com.jakewharton.timber:timber:5.1.0")

    // Xposed Framework (compile-only)
    compileOnly("de.robv.android.xposed:api:82")
    compileOnly("de.robv.android.xposed:api:82:sources")

    // Testing
    testImplementation("junit:junit:4.13.2")
    androidTestImplementation("androidx.test.ext:junit:1.1.5")
    androidTestImplementation("androidx.test.espresso:espresso-core:3.5.1")
}
EOF

# AndroidManifest.xml for B (with Xposed meta-data)
cat > $BASE_DIR/camera-share-b/android/app/src/main/AndroidManifest.xml << 'EOF'
<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android">

    <uses-permission android:name="android.permission.INTERNET" />
    <uses-permission android:name="android.permission.ACCESS_NETWORK_STATE" />

    <application
        android:allowBackup="true"
        android:debuggable="true"
        android:label="@string/app_name">

        <meta-data
            android:name="xposedmodule"
            android:value="true" />
        <meta-data
            android:name="xposeddescription"
            android:value="Camera Share - Virtual Camera Injection Module" />
        <meta-data
            android:name="xposedminversion"
            android:value="54" />

        <activity
            android:name=".MainActivity"
            android:exported="true"
            android:theme="@android:style/Theme.Material.Light.NoActionBar">
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity>

    </application>

</manifest>
EOF

# strings.xml for B
cat > $BASE_DIR/camera-share-b/android/app/src/main/res/values/strings.xml << 'EOF'
<?xml version="1.0" encoding="utf-8"?>
<resources>
    <string name="app_name">Camera Share B</string>
    <string name="device_list">Device List</string>
    <string name="start_receiving">Start Receiving</string>
    <string name="stop_receiving">Stop Receiving</string>
    <string name="connecting">Connecting...</string>
    <string name="receiving">Receiving</string>
    <string name="select_device">Select Device</string>
    <string name="xposed_not_active">Xposed not active</string>
    <string name="switch_camera">Switch Camera</string>
</resources>
EOF

# MainActivity.kt stub for B
cat > $BASE_DIR/camera-share-b/android/app/src/main/kotlin/com/xdesk/camerashare/b/MainActivity.kt << 'EOF'
package com.xdesk.camerashare.b

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            CameraShareBApp()
        }
    }
}

@Composable
fun CameraShareBApp() {
    Box(
        modifier = Modifier.fillMaxSize(),
        contentAlignment = Alignment.Center
    ) {
        Text("Camera Share B - Receiver (Xposed Module)")
    }
}
EOF

# xposed_init for B
cat > $BASE_DIR/camera-share-b/android/app/src/main/assets/xposed_init << 'EOF'
# Xposed module initialization
# Entry point will be com.xdesk.camerashare.b.xposed.CameraHook
EOF

echo "✅ Project initialization complete!"
echo ""
echo "📂 Created structure:"
echo "  mobile-apps/camera-share-a/android/"
echo "  mobile-apps/camera-share-b/android/"
echo ""
echo "🚀 Next steps:"
echo "  1. Open Android Studio"
echo "  2. File → Open → Select mobile-apps/camera-share-a/android"
echo "  3. Wait for Gradle sync to complete"
echo "  4. Repeat for camera-share-b"
echo ""
echo "📝 Both projects are ready for development!"
