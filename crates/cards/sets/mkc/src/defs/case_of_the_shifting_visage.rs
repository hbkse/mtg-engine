use crate::ids::CASE_OF_THE_SHIFTING_VISAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Condition, CopyTargets, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Case of the Shifting Visage: At the beginning of your upkeep, surveil 1.
// To solve — There are fifteen or more cards in your graveyard. (If unsolved, solve at the beginning of your end step.)
// Solved — Whenever you cast a nonlegendary creature spell, copy that spell. (The copy becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::case(
        CASE_OF_THE_SHIFTING_VISAGE,
        "Case of the Shifting Visage",
        "{1}{U}{U}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::Surveil(Amount::Fixed(1)),
        )
        .with_text("At the beginning of your upkeep, surveil 1."),
    )
    .to_solve(
        "There are fifteen or more cards in your graveyard.",
        Condition::AmountAtLeast {
            amount: crate::helpers::count(ObjectFilter::card_in_graveyard().you_own()),
            n: 15,
        },
    )
    .solved(
        Ability::triggered(
            Trigger::you_cast(
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .not_supertype(Supertype::Legendary),
            ),
            vec![],
            // Rule 707.10: nothing is said of new targets, so the copy keeps
            // the spell's.
            Effect::CopySpell {
                spells: Objects::Triggering,
                count: Amount::Fixed(1),
                except: Default::default(),
                copy_targets: CopyTargets::Same,
                copier: PlayerRef::Controller,
                stage: Default::default(),
            },
        )
        .with_text("Whenever you cast a nonlegendary creature spell, copy that spell. (The copy becomes a token.)"),
    )
}
