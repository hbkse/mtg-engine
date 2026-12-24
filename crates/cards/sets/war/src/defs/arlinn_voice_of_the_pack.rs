use crate::helpers::*;
use crate::ids::ARLINN_VOICE_OF_THE_PACK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;

// Arlinn, Voice of the Pack: Each creature you control that's a Wolf or a Werewolf enters with an additional +1/+1 counter on it.
// −2: Create a 2/2 green Wolf creature token.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        ARLINN_VOICE_OF_THE_PACK,
        "Arlinn, Voice of the Pack",
        "{4}{G}{G}",
        "Arlinn",
        7,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: creatures_you_control().subtype("Wolf").subtype("Werewolf"),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::create_tokens(token("war", token_ids::WOLF_2_2_GREEN), 1),
        )
        .with_text("−2: Create a 2/2 green Wolf creature token."),
    )
}
