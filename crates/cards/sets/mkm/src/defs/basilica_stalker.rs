use crate::ids::BASILICA_STALKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Basilica Stalker: Flying
// Whenever this creature deals combat damage to a player, you gain 1 life and surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// Disguise {4}{B} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BASILICA_STALKER, "Basilica Stalker", "{5}{B}", &["Vampire", "Detective"], 3, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![Effect::gain_life(1), Effect::surveil(1)]),
            )
            .with_text("Whenever this creature deals combat damage to a player, you gain 1 life and surveil 1."),
        )
        .with_ability(Ability::disguise("{4}{B}"))
}
