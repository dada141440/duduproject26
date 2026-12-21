import { Composition } from "remotion";
import { DemoVideo } from "./DemoVideo";

export const MyComposition = () => {
  return (
    <Composition
      id="TikTokRustLiteDemo"
      component={DemoVideo}
      durationInFrames={2160}
      fps={30}
      width={1920}
      height={1080}
    />
  );
};
