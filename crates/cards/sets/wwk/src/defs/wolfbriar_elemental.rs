use crate::helpers::*;
use crate::ids::WOLFBRIAR_ELEMENTAL;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Wolfbriar Elemental: Multikicker {G} (You may pay an additional {G} any number of times as you cast this spell.)
// When this creature enters, create a 2/2 green Wolf creature token for each time it was kicked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WOLFBRIAR_ELEMENTAL, "Wolfbriar Elemental", "{2}{G}{G}", &["Elemental"], 4, 4)
        .with_ability(Ability::multikicker("{G}"))
        .with_ability(
            Ability::when_enters(Effect::create_tokens_for(
                PlayerRef::Controller,
                token("wwk", token_ids::WOLF_2_2_GREEN),
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::TimesKicked,
                },
            ))
            .with_text("When this creature enters, create a 2/2 green Wolf creature token for each time it was kicked."),
        )
}
