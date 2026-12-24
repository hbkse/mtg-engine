use crate::helpers::*;
use crate::ids::JUNK_JET;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Junk Jet: When this Equipment enters, create a Junk token. (It's an artifact with "{T}, Sacrifice this token: Exile the top card of your library. You may play that card this turn. Activate only as a sorcery.")
// {3}, Sacrifice another artifact: Double equipped creature's power until end of turn.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(JUNK_JET, "Junk Jet", "{1}{R}", "{1}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("pip", token_ids::JUNK), 1))
                .with_text("When this Equipment enters, create a Junk token. (It's an artifact with \"{T}, Sacrifice this token: Exile the top card of your library. You may play that card this turn. Activate only as a sorcery.\")"),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{3}"),
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control()
                            .other(),
                    ),
                ],
                vec![],
                Effect::double_power(Objects::Attached),
            )
            .with_text("{3}, Sacrifice another artifact: Double equipped creature's power until end of turn."),
        )
}
