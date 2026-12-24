use crate::ids::ABYSSAL_HARVESTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Abyssal Harvester: {T}: Exile target creature card from a graveyard that was put there this turn. Create a token that's a copy of it, except it's a Nightmare in addition to its other types. Then exile all other Nightmare tokens you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABYSSAL_HARVESTER,
        "Abyssal Harvester",
        "{1}{B}{B}",
        &["Demon", "Warlock"],
        3,
        2,
    )
    .with_ability(Ability::activated(
        vec![Cost::Tap],
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .with_type(Creature)
                .entered_zone_this_turn(),
        )],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::CreateTokenCopies {
                attached_to: None,
                tapped: false,
                of: Objects::Target(0),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec!["Nightmare".into()],
                player: None,
                except: Default::default(),
}.named("created"),
            Effect::exile(Objects::Matching(
                ObjectFilter::permanent()
                    .subtype("Nightmare")
                    .token(true)
                    .you_control()
                    .other_than(Objects::named("created")),
            )),
        ]),
    ).with_text("{T}: Exile target creature card from a graveyard that was put there this turn. Create a token that's a copy of it, except it's a Nightmare in addition to its other types. Then exile all other Nightmare tokens you control."))
}
