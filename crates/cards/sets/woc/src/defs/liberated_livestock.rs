use crate::helpers::*;
use crate::ids::LIBERATED_LIVESTOCK;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Liberated Livestock: When this creature dies, create a 1/1 white Cat creature token with lifelink, a 1/1 white Bird creature token with flying, and a 2/4 white Ox creature token. For each of those tokens, you may put an Aura card from your hand and/or graveyard onto the battlefield attached to it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIBERATED_LIVESTOCK,
        "Liberated Livestock",
        "{5}{W}",
        &["Cat", "Bird", "Ox"],
        4,
        6,
    )
    .with_ability(
        Ability::when_dies(Effect::seq(vec![
            Effect::create_together(vec![
                Effect::create_tokens(token("woc", token_ids::CAT_1_1_WHITE_LIFELINK), 1),
                Effect::create_tokens(token("woc", token_ids::BIRD_1_1_WHITE), 1),
                Effect::create_tokens(token("woc", token_ids::OX_2_4_WHITE), 1),
            ])
            .named("tokens"),
            Effect::ForEachObject {
                what: Objects::named("tokens"),
                effect: Box::new(Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandAndGraveyard,
                        // Rule 303.4i: an Aura that can't enchant the token
                        // stays where it is.
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .subtype("Aura")
                            .could_enchant(
                                ObjectFilter::in_zone(FilterZone::Battlefield)
                                    .with(Predicate::Is(Objects::Affected)),
                            ),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Stay,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }
                    .named("aura"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("aura"),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: Some(Objects::Affected),
                    },
                ])),
            },
        ]))
        .with_text("When this creature dies, create a 1/1 white Cat creature token with lifelink, a 1/1 white Bird creature token with flying, and a 2/4 white Ox creature token. For each of those tokens, you may put an Aura card from your hand and/or graveyard onto the battlefield attached to it."),
    )
}
