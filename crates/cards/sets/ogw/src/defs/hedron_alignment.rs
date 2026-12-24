use crate::helpers::*;
use crate::ids::HEDRON_ALIGNMENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Hedron Alignment: Hexproof
// At the beginning of your upkeep, you may reveal your hand. If you do, you win the game if you own a card named Hedron Alignment in exile, in your hand, in your graveyard, and on the battlefield.
// {1}{U}: Scry 1.
pub fn card() -> CardDefinition {
    // "A card named Hedron Alignment you own in [zone]".
    let owned_in = |zone: FilterZone| Condition::AmountAtLeast {
        amount: count(
            ObjectFilter::in_zone(zone)
                .named("Hedron Alignment")
                .you_own(),
        ),
        n: 1,
    };
    CardDefinition::enchantment(HEDRON_ALIGNMENT, "Hedron Alignment", "{2}{U}")
        .with_keywords(&[Keyword::Hexproof])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                // Revealing only shows the hand (rule 701.20b): it's the
                // check that matters.
                Effect::Optional {
                    effect: Box::new(Effect::when(
                        Condition::All(vec![
                            owned_in(FilterZone::Exile),
                            owned_in(FilterZone::Hand),
                            owned_in(FilterZone::Graveyard),
                            owned_in(FilterZone::Battlefield),
                        ]),
                        Effect::win_the_game(),
                    )),
                },
            )
            .with_text("At the beginning of your upkeep, you may reveal your hand. If you do, you win the game if you own a card named Hedron Alignment in exile, in your hand, in your graveyard, and on the battlefield."),
        )
        .with_ability(
            Ability::activated(vec![mana("{1}{U}")], vec![], Effect::scry(1))
                .with_text("{1}{U}: Scry 1."),
        )
}
