use crate::helpers::*;
use crate::ids::FORGOTTEN_HARVEST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Forgotten Harvest: At the beginning of your upkeep, you may exile a land card from your graveyard. If you do, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    let land_card = || {
        ObjectFilter::card_in_graveyard()
            .you_control()
            .with_type(CardType::Land)
    };
    CardDefinition::enchantment(FORGOTTEN_HARVEST, "Forgotten Harvest", "{1}{G}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::creature()],
            // With no land card there's nothing to decide.
            Effect::If {
                condition: one_exists(land_card()),
                then: Box::new(Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::choose_objects(PlayerRef::Controller, land_card(), 1).named("chosen"),
                        Effect::exile(Objects::named("chosen")),
                        plus_one_counter(Objects::Target(0)),
                    ])),
                }),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your upkeep, you may exile a land card from your graveyard. If you do, put a +1/+1 counter on target creature."),
    )
}
