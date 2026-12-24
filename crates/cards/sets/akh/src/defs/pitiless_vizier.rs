use crate::ids::PITILESS_VIZIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Pitiless Vizier: Whenever you cycle or discard a card, this creature gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it. If its toughness is 0 or less, it still dies.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PITILESS_VIZIER, "Pitiless Vizier", "{3}{B}", &["Minotaur", "Cleric"], 4, 2).with_ability(
        Ability::triggered(
            Trigger::discards(Who::You),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Indestructible),
        )
        .with_text("Whenever you cycle or discard a card, this creature gains indestructible until end of turn."),
    )
}
