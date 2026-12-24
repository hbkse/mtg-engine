use crate::helpers::*;
use crate::ids::TRESPASSERS_CURSE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Trespasser's Curse: Enchant player
// Whenever a creature enchanted player controls enters, that player loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        TRESPASSERS_CURSE,
        "Trespasser's Curse",
        "{1}{B}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().controlled_by(ControllerFilter::EnchantedPlayer)),
            vec![],
            Effect::seq(vec![
                lose(1, PlayerRef::EnchantedPlayer),
                Effect::gain_life(1),
            ]),
        )
        .with_text("Whenever a creature enchanted player controls enters, that player loses 1 life and you gain 1 life."),
    )
}
