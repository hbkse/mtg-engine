use crate::helpers::*;
use crate::ids::CURZON_DAX_BOUND_BY_BLOOD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Curzon Dax, Bound by Blood: Whenever another Klingon or Warrior you control dies, Curzon Dax deals 1 damage to each opponent.
// When Curzon Dax dies, you may put a creature card with mana value 3 or less from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CURZON_DAX_BOUND_BY_BLOOD,
        "Curzon Dax, Bound by Blood",
        "{2}{R}{W}",
        &["Trill", "Warrior"],
        4,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::permanent()
                    .subtype("Klingon")
                    .subtype("Warrior")
                    .you_control()
                    .other(),
            ),
            vec![],
            each_opponent_damage(1),
        )
        .with_text("Whenever another Klingon or Warrior you control dies, Curzon Dax deals 1 damage to each opponent."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand()
                    .with_type(CardType::Creature)
                    .max_mana_value(3),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("When Curzon Dax dies, you may put a creature card with mana value 3 or less from your hand onto the battlefield."),
    )
}
