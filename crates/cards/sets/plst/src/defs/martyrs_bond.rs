use crate::helpers::*;
use crate::ids::MARTYRS_BOND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality};

// Martyr's Bond: Whenever this enchantment or another nonland permanent you control is put into a graveyard from the battlefield, each opponent sacrifices a permanent of their choice that shares a card type with it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MARTYRS_BOND, "Martyr's Bond", "{4}{W}{W}").with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    nonland_permanent().you_control(),
                ]),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::permanent().shares(
                    SharedQuality::CardType,
                    ObjectFilter::permanent().among(Objects::Triggering),
                ),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this enchantment or another nonland permanent you control is put into a graveyard from the battlefield, each opponent sacrifices a permanent of their choice that shares a card type with it."),
    )
}
