use crate::helpers::*;
use crate::ids::GOLDSPAN_DRAGON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Goldspan Dragon: Flying, haste
// Whenever this creature attacks or becomes the target of a spell, create a Treasure token.
// Treasures you control have "{T}, Sacrifice this artifact: Add two mana of any one color."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLDSPAN_DRAGON,
        "Goldspan Dragon",
        "{3}{R}{R}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Flying, Haste])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::On(
                    EventFilter::new(EventKind::Targeted)
                        .object(ObjectFilter::attached_self())
                        .by(Who::Any)
                        .with(EventPredicate::TargetedByAbility(false)),
                ),
            ]),
            vec![],
            Effect::create_tokens(token("khm", token_ids::TREASURE), 1),
        )
        .with_text("Whenever this creature attacks or becomes the target of a spell, create a Treasure token."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Treasure").you_control(),
        ability: Box::new(crate::tokens::sacrifice_for_mana(2)),
    }))
}
