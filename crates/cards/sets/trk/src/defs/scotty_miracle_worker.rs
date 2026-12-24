use crate::ids::SCOTTY_MIRACLE_WORKER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Scotty, Miracle Worker: During your main phase, each card in your graveyard has beam me up. The beam me up cost is equal to that spell's mana cost. Scotty can't be beamed up to cast a spell this way. (Only instant and sorcery spells can be cast this way. You may cast a card from your graveyard for its beam me up cost if you also return another creature you control to its owner's hand. Then exile that spell.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCOTTY_MIRACLE_WORKER,
        "Scotty, Miracle Worker",
        "{1}{U}{U}",
        &["Human", "Artificer"],
        2,
        3,
    )
    .legendary()
    // Rules 702.196a-b / 613.1f: a granted beam me up that can't return
    // the creature granting it (201.5a).
    .with_ability(Ability::as_long_as(
        Condition::All(vec![
            Condition::YourTurn,
            Condition::Any(vec![
                Condition::DuringStep(Step::PrecombatMain),
                Condition::DuringStep(Step::PostcombatMain),
            ]),
        ]),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::card_in_graveyard().you_own(),
            ability: Box::new(
                Ability::beam_me_up_equal_to_mana_cost()
                    .except_beaming_up(ObjectFilter::permanent().granting_source()),
            ),
        },
    ))
}
