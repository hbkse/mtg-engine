use crate::helpers::*;
use crate::ids::OVERLORD_OF_THE_MISTMOORS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Overlord of the Mistmoors: Impending 4—{2}{W}{W} (If you cast this spell for its impending cost, it enters with four time counters and isn't a creature until the last is removed. At the beginning of your end step, remove a time counter from it.)
// Whenever this permanent enters or attacks, create two 2/1 white Insect creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OVERLORD_OF_THE_MISTMOORS,
        "Overlord of the Mistmoors",
        "{5}{W}{W}",
        &["Avatar", "Horror"],
        6,
        6,
    )
    .also_type(CardType::Enchantment)
    .impending(4, "{2}{W}{W}")
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::create_tokens(token("dsk", token_ids::INSECT_2_1_WHITE), 2),
        )
        .with_text("Whenever this permanent enters or attacks, create two 2/1 white Insect creature tokens with flying."),
    )
}
