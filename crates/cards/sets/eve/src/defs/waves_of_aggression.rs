use crate::ids::WAVES_OF_AGGRESSION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Waves of Aggression: Untap all creatures that attacked this turn. After this main phase, there is an additional combat phase followed by an additional main phase.
// Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WAVES_OF_AGGRESSION, "Waves of Aggression", "{3}{R/W}{R/W}")
        .with_ability(Ability::retrace())
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::Matching(
                    ObjectFilter::creature().attacked_this_turn(),
                )),
                // Rule 500.8.
                Effect::additional_combat_and_main_phase(),
            ]),
        )
}
