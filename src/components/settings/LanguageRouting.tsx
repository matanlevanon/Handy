import React from "react";
import { useTranslation } from "react-i18next";
import { ToggleSwitch } from "../ui/ToggleSwitch";
import { Dropdown } from "../ui/Dropdown";
import { SettingContainer } from "../ui/SettingContainer";
import { useSettings } from "../../hooks/useSettings";
import { useModelStore } from "../../stores/modelStore";

interface LanguageRoutingProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

const AUTOMATIC = "";

/**
 * Language routing: one shortcut, two loaded models. The detector picks the
 * second model for clips in its language; everything else goes to the
 * selected model.
 */
export const LanguageRouting: React.FC<LanguageRoutingProps> = React.memo(
  ({ descriptionMode = "tooltip", grouped = false }) => {
    const { t } = useTranslation();
    const { getSetting, updateSetting, isUpdating } = useSettings();
    const { models, currentModel } = useModelStore();

    const enabled = getSetting("language_routing_enabled") ?? true;
    const secondModel = getSetting("language_routing_model") ?? AUTOMATIC;
    const mainLanguage = getSetting("language_routing_main_language") ?? "he";
    const secondLanguage =
      getSetting("language_routing_second_language") ?? "en";

    const downloaded = models.filter(
      (m) => m.is_downloaded && m.id !== currentModel,
    );
    const options = [
      {
        value: AUTOMATIC,
        label: t("settings.advanced.languageRouting.model.automatic"),
      },
      ...downloaded.map((m) => ({ value: m.id, label: m.name })),
    ];
    // A configured model that was deleted still shows, so the choice is
    // visible rather than silently replaced.
    if (
      secondModel !== AUTOMATIC &&
      !options.some((o) => o.value === secondModel)
    ) {
      options.push({ value: secondModel, label: secondModel });
    }

    return (
      <>
        <ToggleSwitch
          checked={enabled}
          onChange={(value) => updateSetting("language_routing_enabled", value)}
          isUpdating={isUpdating("language_routing_enabled")}
          label={t("settings.advanced.languageRouting.toggle.label")}
          description={t(
            "settings.advanced.languageRouting.toggle.description",
            {
              main: mainLanguage,
              second: secondLanguage,
            },
          )}
          descriptionMode={descriptionMode}
          grouped={grouped}
        />
        {enabled && (
          <SettingContainer
            title={t("settings.advanced.languageRouting.model.title", {
              second: secondLanguage,
            })}
            description={t(
              "settings.advanced.languageRouting.model.description",
              { second: secondLanguage },
            )}
            descriptionMode={descriptionMode}
            grouped={grouped}
          >
            <Dropdown
              options={options}
              selectedValue={secondModel}
              onSelect={(value) =>
                updateSetting("language_routing_model", value)
              }
              disabled={isUpdating("language_routing_model")}
            />
          </SettingContainer>
        )}
      </>
    );
  },
);
