use crate::helpers::*;
use crate::ids::MADAME_VASTRA;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, Predicate, SourceRelation};

// Madame Vastra: Partner with Jenny Flint (When this creature enters, target player may put Jenny Flint into their hand from their library, then shuffle.)
// Madame Vastra must be blocked if able.
// Whenever a creature dealt damage by Madame Vastra this turn dies, create a Clue token and a Food token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MADAME_VASTRA,
        "Madame Vastra",
        "{2}{G}{U}",
        &["Lizard", "Detective"],
        3,
        3,
    )
    .legendary()
    .partner_with("Jenny Flint")
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::must_be_blocked_if_able(),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::creature().with(Predicate::Source(SourceRelation::DamagedByIt)),
            ),
            vec![],
            Effect::seq(vec![create_clue(), create_food()]),
        )
        .with_text("Whenever a creature dealt damage by Madame Vastra this turn dies, create a Clue token and a Food token."),
    )
}
