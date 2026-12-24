use crate::ids::CHANCELLOR_OF_THE_ANNEX;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Chancellor of the Annex: You may reveal this card from your opening hand. If you do, when each opponent casts their first spell of the game, counter that spell unless that player pays {1}.
// Flying
// Whenever an opponent casts a spell, counter it unless that player pays {1}.
pub fn card() -> CardDefinition {
    let counter_unless_one = || Effect::PayOrElse {
        payer: PlayerRef::Triggering,
        cost: ResolutionCost::Mana {
            mana: ManaCost::parse("{1}").unwrap(),
            life: 0,
        },
        then: None,
        otherwise: Some(Box::new(Effect::counter(Objects::Triggering))),
    };
    CardDefinition::creature(
        CHANCELLOR_OF_THE_ANNEX,
        "Chancellor of the Annex",
        "{4}{W}{W}{W}",
        &["Phyrexian", "Angel"],
        5,
        6,
    )
    // Rule 103.6b: the reveal comes before the first turn, so "their first
    // spell of the game" is the next spell that opponent casts.
    .with_ability(Ability::Static(
        StaticAbility::may_reveal_from_opening_hand_at(
            DelayedAt::NextTime(Box::new(Trigger::casts(
                Who::Opponent,
                ObjectFilter::spell(),
            ))),
            counter_unless_one(),
        ),
    ))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            vec![],
            counter_unless_one(),
        )
        .with_text("Whenever an opponent casts a spell, counter it unless that player pays {1}."),
    )
}
