use crate::ids::MIRKWOOD_ELK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mirkwood Elk: Trample
// Whenever this creature enters or attacks, return target Elf card from your graveyard to your hand. You gain life equal to that card's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIRKWOOD_ELK, "Mirkwood Elk", "{5}{G}", &["Elk"], 6, 6)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().you_own().subtype("Elf"),
                )],
                Effect::seq(vec![
                    Effect::ReturnToHand(Objects::Target(0)),
                    // 0 for a card without power (ruling).
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::Power,
                        },
                    },
                ]),
            )
            .with_text("Whenever this creature enters or attacks, return target Elf card from your graveyard to your hand. You gain life equal to that card's power."),
        )
}
