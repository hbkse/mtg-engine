use crate::ids::SIPHON_INSIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayTerms, PlayUntil, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Siphon Insight: Look at the top two cards of target opponent's library. Exile one of them face down and put the other on the bottom of that library. You may play the exiled card for as long as it remains exiled, and you may spend mana as though it were mana of any color to cast that spell.
// Flashback {1}{U}{B}
pub fn card() -> CardDefinition {
    CardDefinition::instant(SIPHON_INSIGHT, "Siphon Insight", "{U}{B}")
        .with_ability(Ability::flashback("{1}{U}{B}"))
        .spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryOf {
                        of: PlayerRef::Target(0),
                        count: 2,
                    },
                    filter: ObjectFilter::in_zone(FilterZone::Library),
                    min: 1,
                    max: 1,
                    destination: CardDestination::ExileFaceDown,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                }
                .named("taken"),
                Effect::MayPlay {
                    what: Objects::named("taken"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms {
                        any_color: true,
                        ..Default::default()
                    },
                },
            ]),
        )
}
