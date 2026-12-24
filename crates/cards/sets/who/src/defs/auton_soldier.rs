use crate::ids::AUTON_SOLDIER;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Auton Soldier: You may have this creature enter as a copy of any creature on the battlefield, except it isn't legendary, is an artifact in addition to its other types, and has myriad. (Whenever it attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AUTON_SOLDIER,
        "Auton Soldier",
        "{4}{U}{U}",
        &["Alien", "Soldier"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        // Rules 707.9a-b: part of the copy's copiable values.
        except: CopyExceptions {
            not_legendary: true,
            add_types: vec![CardType::Artifact],
            add_abilities: vec![Ability::myriad()],
            ..Default::default()
        },
        then: None,
    }))
}
