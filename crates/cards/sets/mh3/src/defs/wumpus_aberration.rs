use crate::helpers::*;
use crate::ids::WUMPUS_ABERRATION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wumpus Aberration: Devoid (This card has no color.)
// When you cast this spell, if {C} wasn't spent to cast it, target opponent may put a creature card from their hand onto the battlefield.
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WUMPUS_ABERRATION,
        "Wumpus Aberration",
        "{3}{G}",
        &["Eldrazi", "Beast"],
        6,
        6,
    )
    .devoid()
    .with_ability(
        Ability::triggered_if(
            Trigger::you_cast_this_spell(),
            Condition::Not(Box::new(spent(ManaType::Colorless))),
            vec![TargetSpec::opponent()],
            Effect::ChooseCards {
                chooser: PlayerRef::Target(0),
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("When you cast this spell, if {C} wasn't spent to cast it, target opponent may put a creature card from their hand onto the battlefield."),
    )
    .with_keywords(&[Keyword::Trample])
}
