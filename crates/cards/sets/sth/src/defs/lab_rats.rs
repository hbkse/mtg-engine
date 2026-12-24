use crate::ids::LAB_RATS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Lab Rats: Buyback {4} (You may pay an additional {4} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Create a 1/1 black Rat creature token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LAB_RATS, "Lab Rats", "{B}")
        .with_ability(Ability::buyback("{4}"))
        .spell(
            vec![],
            Effect::create_tokens(
                CardDefinition::creature_token("Rat", &[Color::Black], &["Rat"], 1, 1),
                1,
            ),
        )
}
