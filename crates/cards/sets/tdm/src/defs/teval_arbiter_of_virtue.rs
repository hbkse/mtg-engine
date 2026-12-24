use crate::ids::TEVAL_ARBITER_OF_VIRTUE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Teval, Arbiter of Virtue: Flying, lifelink
// Spells you cast have delve. (Each card you exile from your graveyard while casting those spells pays for {1}.)
// Whenever you cast a spell, you lose life equal to its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEVAL_ARBITER_OF_VIRTUE,
        "Teval, Arbiter of Virtue",
        "{2}{B}{G}{U}",
        &["Spirit", "Dragon"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell(),
        ability: Box::new(Ability::Keyword(Keyword::Delve)),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell()),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ManaValue,
                },
            },
        )
        .with_text("Whenever you cast a spell, you lose life equal to its mana value."),
    )
}
