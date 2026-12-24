use crate::ids::FLARE_OF_DENIAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flare of Denial: You may sacrifice a nontoken blue creature rather than pay this spell's mana cost.
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLARE_OF_DENIAL, "Flare of Denial", "{1}{U}{U}")
        // Rule 118.9: an alternative cost with no mana, only a sacrifice.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![Cost::SacrificeMatching(
                ObjectFilter::creature().color(Color::Blue).token(false),
            )],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::object(ObjectFilter::spell())],
            Effect::counter(0),
        )
}
