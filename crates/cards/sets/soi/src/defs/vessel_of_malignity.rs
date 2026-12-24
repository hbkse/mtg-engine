use crate::helpers::*;
use crate::ids::VESSEL_OF_MALIGNITY;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vessel of Malignity: {1}{B}, Sacrifice this enchantment: Target opponent exiles two cards from their hand. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VESSEL_OF_MALIGNITY, "Vessel of Malignity", "{1}{B}").with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![mana("{1}{B}"), Cost::SacrificeThis],
                vec![TargetSpec::opponent()],
                Effect::ChooseCards {
                    chooser: PlayerRef::Target(0),
                    from: CardSource::HandOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_hand(),
                    min: 2,
                    max: 2,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
        })
        .with_text("{1}{B}, Sacrifice this enchantment: Target opponent exiles two cards from their hand. Activate only as a sorcery."),
    )
}
