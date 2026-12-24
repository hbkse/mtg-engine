use crate::helpers::*;
use crate::ids::BLUE_MAGES_CANE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Blue Mage's Cane: Job select
// Equipped creature gets +0/+2, is a Wizard in addition to its other types, and has "Whenever this creature attacks, exile up to one target instant or sorcery card from defending player's graveyard. If you do, copy it. You may cast the copy by paying {3} rather than paying its mana cost."
// Spirit of the Whalaqee — Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BLUE_MAGES_CANE, "Blue Mage's Cane", "{2}{U}", "{2}")
        .with_ability(Ability::job_select())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 2))
        .with_ability(becomes(CharacteristicChanges {
            add_subtypes: strings(&["Wizard"]),
            ..Default::default()
        }))
        .with_ability(have(
            ObjectFilter::attached(),
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    instant_or_sorcery_in_graveyard()
                        .controlled_by(ControllerFilter::DefendingPlayer),
                )
                .optional()],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    // Rules 707.12 / 118.9: the copy is cast while this
                    // resolves, for {3}; nothing exiled leaves nothing to
                    // copy.
                    Effect::cast_copy_of(Objects::named("exiled"), false)
                        .copy_cast_by(vec![mana("{3}")]),
                ]),
            )
            .with_text("Whenever this creature attacks, exile up to one target instant or sorcery card from defending player's graveyard. If you do, copy it. You may cast the copy by paying {3} rather than paying its mana cost."),
        ))
}
