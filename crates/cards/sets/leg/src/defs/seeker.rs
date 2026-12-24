use crate::ids::SEEKER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Seeker: Enchant creature
// Enchanted creature can't be blocked except by artifact creatures and/or white creatures.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SEEKER, "Seeker", "{2}{W}{W}", ObjectFilter::creature()).with_ability(
        // Rule 509.1b: blocked by no creature that's neither an artifact
        // nor white.
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBeBlockedBy(
                ObjectFilter::creature()
                    .with(Predicate::Not(Box::new(Predicate::Type(vec![
                        CardType::Artifact,
                    ]))))
                    .with(Predicate::Not(Box::new(Predicate::Color(vec![
                        Color::White,
                    ])))),
            ),
        }),
    )
}
