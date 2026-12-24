use crate::helpers::*;
use crate::ids::ALTAR_GOLEM;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Altar Golem: Trample
// Altar Golem's power and toughness are each equal to the number of creatures on the battlefield.
// This creature doesn't untap during your untap step.
// Tap five untapped creatures you control: Untap this creature.
pub fn card() -> CardDefinition {
    let creatures = || count(ObjectFilter::creature());
    CardDefinition::creature(ALTAR_GOLEM, "Altar Golem", "{7}", &["Golem"], 0, 0)
        .also_type(CardType::Artifact)
        .star_pt(true, true)
        .with_keywords(&[Keyword::Trample])
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: creatures(),
                toughness: creatures(),
            },
        ))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(
                    ObjectFilter::creature().you_control().tapped(false),
                    5,
                )],
                vec![],
                Effect::Untap(Objects::This),
            )
            .with_text("Tap five untapped creatures you control: Untap this creature."),
        )
}
