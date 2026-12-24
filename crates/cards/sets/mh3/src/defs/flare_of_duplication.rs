use crate::helpers::*;
use crate::ids::FLARE_OF_DUPLICATION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flare of Duplication: You may sacrifice a nontoken red creature rather than pay this spell's mana cost.
// Copy target instant or sorcery spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLARE_OF_DUPLICATION, "Flare of Duplication", "{1}{R}{R}")
        // Rule 118.9.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![Cost::SacrificeMatching(
                ObjectFilter::creature().color(Color::Red).token(false),
            )],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::object(instant_or_sorcery_spell())],
            // Rule 707.10c: the copy's controller may choose new targets.
            Effect::copy_spell(0),
        )
}
