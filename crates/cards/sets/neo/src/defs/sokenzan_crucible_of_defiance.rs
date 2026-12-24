use crate::helpers::*;
use crate::ids::SOKENZAN_CRUCIBLE_OF_DEFIANCE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;

// Sokenzan, Crucible of Defiance: {T}: Add {R}.
// Channel — {3}{R}, Discard this card: Create two 1/1 colorless Spirit creature tokens. They gain haste until end of turn. This ability costs {1} less to activate for each legendary creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::land(
        SOKENZAN_CRUCIBLE_OF_DEFIANCE,
        "Sokenzan, Crucible of Defiance",
    )
    .legendary()
    .with_ability(Ability::tap_for_mana(ManaType::Red))
    .with_ability(legendary_channel(
        "{3}{R}",
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("neo", token_ids::SPIRIT_1_1_COLORLESS), 2).named("created"),
            Effect::gain_keyword(Objects::named("created"), Keyword::Haste),
        ]),
        "Channel — {3}{R}, Discard this card: Create two 1/1 colorless Spirit creature tokens. They gain haste until end of turn. This ability costs {1} less to activate for each legendary creature you control.",
    ))
}
