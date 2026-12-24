use crate::helpers::*;
use crate::ids::LODESTONE_NEEDLE_GUIDESTONE_COMPASS;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Lodestone Needle: Flash
// When this artifact enters, tap up to one target artifact or creature and put two stun counters on it.
// Craft with artifact {2}{U} ({2}{U}, Exile this artifact, Exile another artifact you control or an artifact card from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
// // Guidestone Compass: {1}, {T}: Target creature you control explores. Activate only as a sorcery. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on that creature, then put the card back or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LODESTONE_NEEDLE_GUIDESTONE_COMPASS, "Lodestone Needle", "{1}{U}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(artifact_or_creature()).optional()],
                tap_and_stun_counters(Objects::Target(0), Amount::Fixed(2)),
            )
            .with_text("When this artifact enters, tap up to one target artifact or creature and put two stun counters on it."),
        )
        .with_ability(craft_with("artifact", CardType::Artifact, "{2}{U}"))
        .with_back_face(
            CardDefinition::artifact(LODESTONE_NEEDLE_GUIDESTONE_COMPASS, "Guidestone Compass", "")
                .with_color_indicator(&[Color::Blue])
                .with_ability(
                    Ability::activated_sorcery(
                        vec![mana("{1}"), Cost::Tap],
                        vec![TargetSpec::creature().you_control()],
                        Effect::explores(Objects::Target(0)),
                    )
                    .with_text("{1}, {T}: Target creature you control explores. Activate only as a sorcery."),
                ),
        )
}
