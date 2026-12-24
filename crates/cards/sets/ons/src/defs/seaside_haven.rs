use crate::helpers::*;
use crate::ids::SEASIDE_HAVEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;

// Seaside Haven: {T}: Add {C}.
// {W}{U}, {T}, Sacrifice a Bird: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::land(SEASIDE_HAVEN, "Seaside Haven")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{W}{U}"), Cost::Tap, sacrifice_a("Bird")],
                vec![],
                Effect::draw(1),
            )
            .with_text("{W}{U}, {T}, Sacrifice a Bird: Draw a card."),
        )
}
