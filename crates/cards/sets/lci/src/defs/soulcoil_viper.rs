use crate::helpers::*;
use crate::ids::SOULCOIL_VIPER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Soulcoil Viper: {B}, {T}, Sacrifice this creature: Return target creature card from your graveyard to the battlefield with a finality counter on it. Activate only as a sorcery. (If a creature with a finality counter on it would die, exile it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOULCOIL_VIPER, "Soulcoil Viper", "{2}{B}", &["Snake"], 2, 3)
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{B}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                mtg_engine_core::effect::Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![(
                        mtg_engine_core::object::CounterKind::finality(),
                        mtg_engine_core::effect::Amount::Fixed(1),
                    )],
                    under: None,
                    attached_to: None,
                },
            )
            .with_text("{B}, {T}, Sacrifice this creature: Return target creature card from your graveyard to the battlefield with a finality counter on it. Activate only as a sorcery."),
        )
}
