use crate::helpers::*;
use crate::ids::TREACHEROUS_BLESSING;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Treacherous Blessing: When this enchantment enters, draw three cards.
// Whenever you cast a spell, you lose 1 life.
// When this enchantment becomes the target of a spell or ability, sacrifice it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TREACHEROUS_BLESSING, "Treacherous Blessing", "{2}{B}")
        .with_ability(
            Ability::when_enters(Effect::draw(3))
                .with_text("When this enchantment enters, draw three cards."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell()),
                vec![],
                lose(1, PlayerRef::Controller),
            )
            .with_text("Whenever you cast a spell, you lose 1 life."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
                vec![],
                Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
            )
            .with_text(
                "When this enchantment becomes the target of a spell or ability, sacrifice it.",
            ),
        )
}
