use crate::helpers::*;
use crate::ids::BRENARD_GINGER_SCULPTOR;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::FilterZone;

// Brenard, Ginger Sculptor: Each creature you control that's a Food or a Golem gets +2/+2 and has trample.
// Whenever another nontoken creature you control dies, you may exile it. If you do, create a token that's a copy of that creature, except it's a 1/1 Food Golem artifact creature in addition to its other types and it has "{2}, {T}, Sacrifice this token: You gain 3 life."
pub fn card() -> CardDefinition {
    let baked = || creatures_you_control().subtype("Food").subtype("Golem");
    CardDefinition::creature(
        BRENARD_GINGER_SCULPTOR,
        "Brenard, Ginger Sculptor",
        "{1}{G}{W}{U}",
        &["Human", "Artificer"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::anthem(baked(), 2, 2))
    .with_ability(Ability::grant(baked(), Keyword::Trample))
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other().token(false)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::Triggering),
                    // "If you do": it was exiled from the graveyard.
                    Effect::when(
                        Condition::Happened {
                            event: EventFilter::new(EventKind::ZoneChange)
                                .from(FilterZone::Graveyard)
                                .to(FilterZone::Exile),
                            window: Window::ThisResolution,
                        },
                        // Rule 608.2h: the creature as it last existed.
                        token_copy(
                            Objects::Triggering,
                            CopyExceptions {
                                power_toughness: Some((1, 1)),
                                add_types: vec![CardType::Artifact, CardType::Creature],
                                add_subtypes: strings(&["Food", "Golem"]),
                                add_abilities: vec![food_ability("token")],
                                ..Default::default()
                            },
                        ),
                    ),
                ])),
            },
        )
        .with_text("Whenever another nontoken creature you control dies, you may exile it. If you do, create a token that's a copy of that creature, except it's a 1/1 Food Golem artifact creature in addition to its other types and it has \"{2}, {T}, Sacrifice this token: You gain 3 life.\""),
    )
}
