use crate::helpers::*;
use crate::ids::SHIFTING_WOODLAND;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::Green;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Shifting Woodland: This land enters tapped unless you control a Forest.
// {T}: Add {G}.
// Delirium — {2}{G}{G}: This land becomes a copy of target permanent card in your graveyard until end of turn. Activate only if there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::land(SHIFTING_WOODLAND, "Shifting Woodland")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent().subtype("Forest"),
        )))
        .with_ability(Ability::tap_for_mana(Green))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(delirium()),
                ..ActivatedAbility::new(
                    vec![mana("{2}{G}{G}")],
                    vec![TargetSpec::object(
                        permanent_card(FilterZone::Graveyard).you_own(),
                    )],
                    Effect::BecomeCopy {
                        what: Objects::This,
                        of: Objects::Target(0),
                        except: Default::default(),
                        keep_this_ability: false,
                        until_end_of_turn: true,
                    },
                )
            })
            .with_text("Delirium — {2}{G}{G}: This land becomes a copy of target permanent card in your graveyard until end of turn. Activate only if there are four or more card types among cards in your graveyard."),
        )
}
