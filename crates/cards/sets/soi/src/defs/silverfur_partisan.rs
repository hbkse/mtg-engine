use crate::helpers::*;
use crate::ids::SILVERFUR_PARTISAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Silverfur Partisan: Trample
// Whenever a Wolf or Werewolf you control becomes the target of an instant or sorcery spell, create a 2/2 green Wolf creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVERFUR_PARTISAN,
        "Silverfur Partisan",
        "{2}{G}",
        &["Wolf", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(
                        ObjectFilter::permanent()
                            .you_control()
                            .with(Predicate::Subtype(vec!["Wolf".into(), "Werewolf".into()])),
                    )
                    .source(instant_or_sorcery_spell()),
            ),
            vec![],
            Effect::create_tokens(token("soi", token_ids::WOLF_2_2_GREEN), 1),
        )
        .with_text("Whenever a Wolf or Werewolf you control becomes the target of an instant or sorcery spell, create a 2/2 green Wolf creature token."),
    )
}
