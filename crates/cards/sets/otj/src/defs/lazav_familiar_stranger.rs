use crate::helpers::*;
use crate::ids::LAZAV_FAMILIAR_STRANGER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Lazav, Familiar Stranger: Whenever you commit a crime, put a +1/+1 counter on Lazav. Then you may exile a card from a graveyard. If a creature card was exiled this way, you may have Lazav become a copy of that card until end of turn. This ability triggers only once each turn. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAZAV_FAMILIAR_STRANGER,
        "Lazav, Familiar Stranger",
        "{1}{U}{B}",
        &["Shapeshifter"],
        1,
        4,
    )
    .legendary()
    // Rule 700.13.
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::commits_crime(Who::You),
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_graveyard(),
                    count: mtg_engine_core::effect::Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }.named("chosen"),
                Effect::exile(Objects::named("chosen")).named("exiled"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(
                            ObjectFilter::card_in_exile()
                                .among(Objects::named("exiled"))
                                .with_type(CardType::Creature),
                        ),
                        n: 1,
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::BecomeCopy {
                            what: Objects::This,
                            of: Objects::named("exiled"),
                            except: CopyExceptions::default(),
                            keep_this_ability: false,
                            until_end_of_turn: true,
                        }),
                    },
                ),
            ]),
        )
        .with_text("Whenever you commit a crime, put a +1/+1 counter on Lazav. Then you may exile a card from a graveyard. If a creature card was exiled this way, you may have Lazav become a copy of that card until end of turn. This ability triggers only once each turn."),
    )
}
