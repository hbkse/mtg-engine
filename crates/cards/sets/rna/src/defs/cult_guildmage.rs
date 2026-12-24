use crate::helpers::*;
use crate::ids::CULT_GUILDMAGE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Cult Guildmage: {3}{B}, {T}: Target player discards a card. Activate only as a sorcery.
// {R}, {T}: This creature deals 1 damage to target opponent or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CULT_GUILDMAGE,
        "Cult Guildmage",
        "{B}{R}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![mana("{3}{B}"), Cost::Tap],
                vec![TargetSpec::player()],
                discard_for(1, PlayerRef::Target(0)),
            )
        })
        .with_text("{3}{B}, {T}: Target player discards a card. Activate only as a sorcery."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Player(ControllerFilter::Opponent),
                TargetFilter::Object(ObjectFilter::permanent().with_type(CardType::Planeswalker)),
            ]))],
            Effect::damage(1, 0),
        )
        .with_text("{R}, {T}: This creature deals 1 damage to target opponent or planeswalker."),
    )
}
