use crate::helpers::*;
use crate::ids::DEAD_RECKONING;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dead Reckoning: You may put target creature card from your graveyard on top of your library. If you do, Dead Reckoning deals damage equal to that card's power to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEAD_RECKONING, "Dead Reckoning", "{1}{B}{B}").spell(
        vec![
            TargetSpec::object(creature_card_in_your_graveyard()),
            TargetSpec::creature().separate_word(),
        ],
        Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Top,
                },
                // Rule 608.2h (ruling): the card's power as it was in the
                // graveyard: the target as it last existed there (it isn't
                // followed into the hidden library, 400.7j).
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(1),
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    },
                },
            ])),
        },
    )
}
