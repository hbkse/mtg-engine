use crate::helpers::*;
use crate::ids::CAMEL;
use mtg_engine_core::ability::{Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Camel: Banding (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
// As long as this creature is attacking, prevent all damage Deserts would deal to this creature and to creatures banded with this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CAMEL, "Camel", "{W}", &["Camel"], 0, 1)
        .with_keywords(&[Keyword::Banding])
        // Rule 702.22f: its band as it is when the damage would be dealt.
        .with_ability(self_static(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().attacking(),
            },
            StaticAbility::Prevent {
                then: None,
                combat: None,
                to: Some(ObjectFilter::creature().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::creature().banded_with(ObjectFilter::attached_self()),
                ])),
                from: Some(ObjectFilter::in_zone(FilterZone::Any).subtype("Desert")),
                to_player: None,
                amount: Default::default(),
            },
        ))
}
