# JNA binds the library directly and looks members up by name, so its classes and the
# generated uniffi bindings must survive shrinking and renaming.
-keep class com.sun.jna.** { *; }
-keepclassmembers class * extends com.sun.jna.** { *; }
-keep class uniffi.** { *; }

# JNA also carries desktop-only code paths that Android never loads.
-dontwarn java.awt.**
