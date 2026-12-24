use crate::ids::SCREAMER_KILLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Screamer-Killer: Trample
// Bio-Plasmic Scream — Whenever you cast a creature spell with mana value 5 or greater, this creature deals 5 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCREAMER_KILLER,
        "Screamer-Killer",
        "{4}{R}",
        &["Tyranid"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .min_mana_value(5),
            ),
            vec![TargetSpec::any_target()],
            Effect::damage(5, 0),
        )
        .with_text("Bio-Plasmic Scream — Whenever you cast a creature spell with mana value 5 or greater, this creature deals 5 damage to any target."),
    )
}
