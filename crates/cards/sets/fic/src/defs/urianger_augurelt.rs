use crate::helpers::*;
use crate::ids::URIANGER_AUGURELT;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Urianger Augurelt: Whenever you play a land from exile or cast a spell from exile, you gain 2 life.
// Draw Arcanum — {T}: Look at the top card of your library. You may exile it face down.
// Play Arcanum — {T}: Until end of turn, you may play cards exiled with Urianger Augurelt. Spells you cast this way cost {2} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URIANGER_AUGURELT,
        "Urianger Augurelt",
        "{W}{U}",
        &["Elf", "Advisor"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::On(
                    EventFilter::new(EventKind::LandPlayed)
                        .by(Who::You)
                        .from(FilterZone::Exile),
                ),
                Trigger::you_cast(ObjectFilter::spell().cast_from(FilterZone::Exile)),
            ]),
            vec![],
            Effect::gain_life(2),
        )
        .with_text("Whenever you play a land from exile or cast a spell from exile, you gain 2 life."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryOf {
                        of: PlayerRef::Controller,
                        count: 1,
                    },
                    filter: ObjectFilter::card_in_library(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("taken"),
                // Rules 406.3 / 607.2a: linked to the ability below; who
                // looked at it may keep looking.
                Effect::ExileFaceDownWithSource(Objects::named("taken")),
            ]),
        )
        .with_text("Draw Arcanum — {T}: Look at the top card of your library. You may exile it face down."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::grant_player_abilities(vec![
                Ability::Static(StaticAbility::may_play(
                    ObjectFilter::card_in_exile().exiled_with_source(),
                )),
                Ability::Static(StaticAbility::PlayedThisWayCostsLess(2)),
            ]),
        )
        .with_text("Play Arcanum — {T}: Until end of turn, you may play cards exiled with Urianger Augurelt. Spells you cast this way cost {2} less to cast."),
    )
}
