use crate::helpers::*;
use crate::ids::UNBREAKABLE_BOND;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Unbreakable Bond: Return target creature card from your graveyard to the battlefield with a lifelink counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNBREAKABLE_BOND, "Unbreakable Bond", "{4}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![(named("lifelink"), Amount::Fixed(1))],
        },
    )
}
