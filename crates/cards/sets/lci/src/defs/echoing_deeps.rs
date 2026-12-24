use crate::ids::ECHOING_DEEPS;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Echoing Deeps: You may have this land enter tapped as a copy of any land card in a graveyard, except it's a Cave in addition to its other types.
// {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::land(ECHOING_DEEPS, "Echoing Deeps")
        .with_subtypes(&["Cave"])
        // Rules 614.1c / 707.9e: tapped only if it enters as a copy.
        .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::card_in_graveyard().with_type(CardType::Land),
            except: CopyExceptions {
                add_subtypes: vec!["Cave".into()],
                enters_tapped: true,
                ..Default::default()
            },
            then: None,
        }))
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
}
