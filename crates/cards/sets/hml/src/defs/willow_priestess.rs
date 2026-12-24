use crate::helpers::ice_age::put_from_hand;
use crate::helpers::*;
use crate::ids::WILLOW_PRIESTESS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Willow Priestess: {T}: You may put a Faerie permanent card from your hand onto the battlefield.
// {2}{G}: Target green creature gains protection from black until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILLOW_PRIESTESS,
        "Willow Priestess",
        "{2}{G}{G}",
        &["Faerie", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], put_from_hand("Faerie")).with_text(
            "{T}: You may put a Faerie permanent card from your hand onto the battlefield.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().color(Color::Green),
            )],
            Effect::gain_ability(
                Objects::Target(0),
                Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(Color::Black)),
            ),
        )
        .with_text("{2}{G}: Target green creature gains protection from black until end of turn."),
    )
}
