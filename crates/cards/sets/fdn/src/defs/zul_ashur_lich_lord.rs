use crate::ids::ZUL_ASHUR_LICH_LORD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects, PlayUntil};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Zul Ashur, Lich Lord: Ward—Pay 2 life. {T}: You may cast target Zombie creature card from your graveyard this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZUL_ASHUR_LICH_LORD,
        "Zul Ashur, Lich Lord",
        "{1}{B}",
        &["Zombie", "Warlock"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::ward("", 2))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(Creature)
                    .subtype("Zombie"),
            )],
            Effect::MayPlay {
                what: Objects::Target(0),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: true,
                terms: Default::default(),
            },
        )
        .with_text("{T}: You may cast target Zombie creature card from your graveyard this turn."),
    )
}
