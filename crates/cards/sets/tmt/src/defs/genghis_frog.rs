use crate::helpers::*;
use crate::ids::GENGHIS_FROG;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Genghis Frog: Trample
// Whenever Genghis Frog or another Mutant you control enters, create a Mutagen token. (It's an artifact with "{1}, {T}, Sacrifice this token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GENGHIS_FROG,
        "Genghis Frog",
        "{G}{U}",
        &["Frog", "Mutant", "Rogue"],
        1,
        3,
    )
    .legendary()
    .with_ability(Ability::Keyword(Keyword::Trample))
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().you_control().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().you_control().subtype("Mutant"),
            ])),
            vec![],
            Effect::create_tokens(token("tmt", token_ids::MUTAGEN), 1),
        )
        .with_text(
            "Whenever Genghis Frog or another Mutant you control enters, create a Mutagen token.",
        ),
    )
}
