use crate::helpers::*;
use crate::ids::GEODE_GOLEM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Geode Golem: Trample
// Whenever this creature deals combat damage to a player, you may cast your commander from the command zone without paying its mana cost. (You still pay any additional costs.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GEODE_GOLEM, "Geode Golem", "{5}", &["Golem"], 5, 3)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                // Rule 903.3: of two commanders, one is cast ("your
                // commander", as one is chosen).
                Effect::cast_any_number(
                    Objects::Matching(
                        ObjectFilter::in_zone(FilterZone::Command)
                            .commander()
                            .owned_by(ControllerFilter::You),
                    ),
                    true,
                )
                .cast_up_to(1),
            ).with_text("Whenever this creature deals combat damage to a player, you may cast your commander from the command zone without paying its mana cost. (You still pay any additional costs.)"),
        )
}
