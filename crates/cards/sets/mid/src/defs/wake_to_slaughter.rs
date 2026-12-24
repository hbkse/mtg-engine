use crate::helpers::*;
use crate::ids::WAKE_TO_SLAUGHTER;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Wake to Slaughter: Choose up to two target creature cards in your graveyard. An opponent chooses one of them. Return that card to your hand. Return the other to the battlefield under your control. It gains haste. Exile it at the beginning of the next end step.
// Flashback {4}{B}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    let targeted = || ObjectFilter::in_zone(FilterZone::Graveyard).among_targets();
    CardDefinition::sorcery(WAKE_TO_SLAUGHTER, "Wake to Slaughter", "{3}{B}{R}")
        .with_ability(Ability::flashback("{4}{B}{R}"))
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard()).up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                // Rule 608.2d: an opponent chooses which one goes to your hand.
                Effect::choose_objects(PlayerRef::EachOpponent, targeted(), 1).named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
                // The other target, if there is one.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(targeted()),
                        n: 1,
                    },
                    Effect::seq(vec![
                        Effect::put_onto_battlefield(Objects::Matching(targeted()))
                            .named("entered"),
                        gains_keyword_indefinitely(Objects::named("entered"), Haste),
                        at_next_end_step(Effect::exile(Objects::named("entered"))),
                    ]),
                ),
            ]),
        )
}
