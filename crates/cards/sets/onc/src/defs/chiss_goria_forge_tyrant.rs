use crate::helpers::*;
use crate::ids::CHISS_GORIA_FORGE_TYRANT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Chiss-Goria, Forge Tyrant: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Flying, haste
// Whenever Chiss-Goria attacks, exile the top five cards of your library. You may cast an artifact spell from among them this turn. If you do, it has affinity for artifacts.
pub fn card() -> CardDefinition {
    let artifacts = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control()
    };
    CardDefinition::creature(CHISS_GORIA_FORGE_TYRANT, "Chiss-Goria, Forge Tyrant", "{6}{R}{R}{R}", &["Dragon"], 5, 4)
.legendary()
.with_ability(Ability::Affinity(artifacts()))
.with_keywords(&[Keyword::Flying, Keyword::Haste])
.with_ability(Ability::triggered(
    Trigger::this_attacks(),
    vec![],
    Effect::seq(vec![
        Effect::exile(Objects::TopOfLibrary { of: PlayerRef::Controller, count: Box::new(Amount::Fixed(5)) }).named("exiled"),
        Effect::rule_about(Objects::named("exiled"), |them| StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter { zone: FilterZone::Stack, ..them }.with_type(CardType::Artifact),
            ability: Box::new(Ability::Affinity(artifacts())),
        }),
        Effect::MayPlay {
            what: Objects::named("exiled"),
            choose: None,
            until: PlayUntil::EndOfTurn,
            free: false,
            cast_only: true,
            terms: PlayTerms {
                up_to: Some(1),
                spells: Some(ObjectFilter::spell().with_type(CardType::Artifact)),
                ..Default::default()
            },
        },
    ]),
).with_text("Whenever Chiss-Goria attacks, exile the top five cards of your library. You may cast an artifact spell from among them this turn. If you do, it has affinity for artifacts."))
}
