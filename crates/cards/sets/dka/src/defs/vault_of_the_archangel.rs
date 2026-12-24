use crate::helpers::*;
use crate::ids::VAULT_OF_THE_ARCHANGEL;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;

// Vault of the Archangel: {T}: Add {C}.
// {2}{W}{B}, {T}: Creatures you control gain deathtouch and lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(VAULT_OF_THE_ARCHANGEL, "Vault of the Archangel")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W}{B}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Deathtouch),
                    Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Lifelink),
                ]),
            )
            .with_text("{2}{W}{B}, {T}: Creatures you control gain deathtouch and lifelink until end of turn."),
        )
}
