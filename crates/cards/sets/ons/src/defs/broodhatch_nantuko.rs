use crate::helpers::*;
use crate::ids::BROODHATCH_NANTUKO;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Broodhatch Nantuko: Whenever this creature is dealt damage, you may create that many 1/1 green Insect creature tokens.
// Morph {2}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BROODHATCH_NANTUKO,
        "Broodhatch Nantuko",
        "{1}{G}",
        &["Insect", "Druid"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            may(Effect::create_tokens_for(
                PlayerRef::Controller,
                token("ons", token_ids::INSECT_1_1_GREEN),
                Amount::EventAmount,
            )),
        )
        .with_text("Whenever this creature is dealt damage, you may create that many 1/1 green Insect creature tokens."),
    )
    .with_ability(Ability::morph("{2}{G}"))
}
