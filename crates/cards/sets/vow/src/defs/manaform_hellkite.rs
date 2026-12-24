use crate::helpers::*;
use crate::ids::MANAFORM_HELLKITE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Manaform Hellkite: Flying
// Whenever you cast a noncreature spell, create an X/X red Dragon Illusion creature token with flying and haste, where X is the amount of mana spent to cast that spell. Exile that token at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MANAFORM_HELLKITE, "Manaform Hellkite", "{2}{R}{R}", &["Dragon"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, noncreature_spell()),
                vec![],
                Effect::seq(vec![
                    Effect::sized_tokens(
                        token("vow", token_ids::DRAGON_ILLUSION),
                        Amount::Fixed(1),
                        mana_spent_on(Objects::Triggering),
                    ).named("created"),
                    at_next_end_step(Effect::exile(Objects::named("created"))),
                ]),
            )
            .with_text("Whenever you cast a noncreature spell, create an X/X red Dragon Illusion creature token with flying and haste, where X is the amount of mana spent to cast that spell. Exile that token at the beginning of the next end step."),
        )
}
