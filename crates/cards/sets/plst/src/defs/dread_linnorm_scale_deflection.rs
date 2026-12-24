use crate::helpers::*;
use crate::ids::DREAD_LINNORM_SCALE_DEFLECTION;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dread Linnorm: This creature can't be blocked by creatures with power 3 or less.
// // Scale Deflection: Put two +1/+1 counters on target creature and untap it. It gains hexproof until end of turn. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAD_LINNORM_SCALE_DEFLECTION,
        "Dread Linnorm",
        "{6}{G}",
        &["Snake", "Dragon"],
        7,
        6,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(3)),
    }))
    .with_adventure(
        CardDefinition::instant(DREAD_LINNORM_SCALE_DEFLECTION, "Scale Deflection", "{3}{G}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    plus_one(Objects::Target(0), 2),
                    Effect::Untap(Objects::Target(0)),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
                ]),
            ),
    )
}
