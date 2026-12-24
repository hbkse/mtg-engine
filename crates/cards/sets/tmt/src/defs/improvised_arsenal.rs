use crate::helpers::*;
use crate::ids::IMPROVISED_ARSENAL;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Improvised Arsenal: Equipped creature gets +1/+0 for each artifact you control.
// {4}{R}: Create a token that's a copy of this Equipment.
// Equip {R}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(IMPROVISED_ARSENAL, "Improvised Arsenal", "{1}{R}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: artifacts_you_control(),
            toughness: Amount::Fixed(0),
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{4}{R}")],
                vec![],
                Effect::CreateTokenCopies {
                    attached_to: None,
                    tapped: false,
                    of: Objects::This,
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: CopyExceptions::default(),
                },
            )
            .with_text("{4}{R}: Create a token that's a copy of this Equipment."),
        )
        .with_ability(Ability::equip("{R}"))
}
