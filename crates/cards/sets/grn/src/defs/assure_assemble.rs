use crate::helpers::*;
use crate::ids::ASSURE_ASSEMBLE;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Indestructible;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Assure // Assemble
// Assure ({G/W}{G/W}, Instant): Put a +1/+1 counter on target creature. That creature gains indestructible until end of turn.
// Assemble ({4}{G}{W}, Instant): Create three 2/2 green and white Elf Knight creature tokens with vigilance.
pub fn card() -> CardDefinition {
    let id = ASSURE_ASSEMBLE;
    // Rules 709.1 / 709.3b: a split card.
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Assure", "{G/W}{G/W}").spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                plus_one_counter(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Indestructible),
            ]),
        ),
        CardDefinition::instant(id, "Assemble", "{4}{G}{W}").spell(
            vec![],
            Effect::create_tokens(token("grn", token_ids::ELF_KNIGHT), 3),
        ),
    )
}
