use crate::helpers::*;
use crate::ids::HOFRI_GHOSTFORGE;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Hofri Ghostforge: Spirits you control get +1/+1 and have trample and haste.
// Whenever another nontoken creature you control dies, exile it. If you do, create a token that's a copy of that creature, except it's a Spirit in addition to its other types and it has "When this token leaves the battlefield, return the exiled card to its owner's graveyard."
pub fn card() -> CardDefinition {
    let spirits = || ObjectFilter::permanent().you_control().subtype("Spirit");
    CardDefinition::creature(
        HOFRI_GHOSTFORGE,
        "Hofri Ghostforge",
        "{3}{R}{W}",
        &["Dwarf", "Cleric"],
        4,
        5,
    )
    .legendary()
    .with_ability(Ability::anthem(spirits(), 1, 1))
    .with_ability(Ability::grant(spirits(), Trample))
    .with_ability(Ability::grant(spirits(), Haste))
    .with_ability(
        // Rules 603.10a / 707.9a: the card in the graveyard is copied as it
        // last existed on the battlefield.
        Ability::triggered(
            Trigger::dies(creatures_you_control().token(false).other()),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::Triggering).named("exiled"),
                // "If you do".
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("exiled"),
                        filter: ObjectFilter::in_zone(FilterZone::Exile),
                    },
                    Effect::seq(vec![
                        Effect::CreateTokenCopies {
                            attached_to: None,
                            tapped: false,
                            of: Objects::Triggering,
                            count: Amount::Fixed(1),
                            extra: vec![Ability::triggered(
                                Trigger::this_leaves(),
                                vec![],
                                Effect::PutIntoGraveyard(Objects::ExiledWithThis),
                            )
                            .with_text("When this token leaves the battlefield, return the exiled card to its owner's graveyard.")],
                            extra_subtypes: vec![],
                            player: None,
                            except: CopyExceptions {
                                add_subtypes: vec!["Spirit".into()],
                                ..Default::default()
                            },
}.named("created"),
                        // Rule 607.2a: "the exiled card" of the token's
                        // ability.
                        Effect::exiled_with(Objects::named("exiled"), Objects::named("created")),
                    ]),
                ),
            ]),
        )
        .with_text("Whenever another nontoken creature you control dies, exile it. If you do, create a token that's a copy of that creature, except it's a Spirit in addition to its other types and it has \"When this token leaves the battlefield, return the exiled card to its owner's graveyard.\""),
    )
}
