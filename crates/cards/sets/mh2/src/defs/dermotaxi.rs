use crate::helpers::*;
use crate::ids::DERMOTAXI;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dermotaxi: Imprint — As this Vehicle enters, exile a creature card from a graveyard.
// Tap two untapped creatures you control: Until end of turn, this Vehicle becomes a copy of the exiled card, except it's a Vehicle artifact in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DERMOTAXI, "Dermotaxi", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(0, 0)
        // Rule 614.13: any player's graveyard. 607.2a: the card is remembered,
        // as what it exiles as a copy of something else isn't "the exiled card".
        .with_ability(Ability::Static(StaticAbility::AsEntersExile {
            filter: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            max: Some(Amount::Fixed(1)),
            min: Some(Amount::Fixed(1)),
            then: Some(Box::new(Effect::Remember(Objects::named("exiled")))),
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(creatures_you_control(), 2)],
                vec![],
                Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Matching(ObjectFilter::card_in_exile().remembered_by_source()),
                    except: CopyExceptions {
                        add_types: vec![CardType::Artifact],
                        add_subtypes: vec!["Vehicle".to_string()],
                        ..Default::default()
                    },
                    keep_this_ability: false,
                    until_end_of_turn: true,
                },
            )
            .with_text("Tap two untapped creatures you control: Until end of turn, this Vehicle becomes a copy of the exiled card, except it's a Vehicle artifact in addition to its other types."),
        )
}
