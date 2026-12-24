use crate::ids::SCRYB_RANGER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Scryb Ranger: Flash
// Flying, protection from blue
// Return a Forest you control to its owner's hand: Untap target creature. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCRYB_RANGER, "Scryb Ranger", "{1}{G}", &["Faerie", "Ranger"], 1, 1)
        .with_keywords(&[Keyword::Flash, Keyword::Flying])
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).color(Color::Blue),
        ))
        .with_ability(
            Ability::activated_once_per_turn(
                vec![Cost::ReturnMatching {
                    filter: ObjectFilter::permanent().subtype("Forest").you_control(),
                    count: 1,
                }],
                vec![TargetSpec::creature()],
                Effect::Untap(Objects::Target(0)),
            )
            .with_text("Return a Forest you control to its owner's hand: Untap target creature. Activate only once each turn."),
        )
}
