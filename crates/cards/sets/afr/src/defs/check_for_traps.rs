use crate::helpers::lose;
use crate::ids::CHECK_FOR_TRAPS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Check for Traps: Target opponent reveals their hand. You choose a nonland card from it. Exile that card. If an instant card or a card with flash is exiled this way, they lose 1 life. Otherwise, you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHECK_FOR_TRAPS, "Check for Traps", "{1}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            Effect::if_else(
                Condition::Matches {
                    what: Objects::named("taken"),
                    filter: ObjectFilter::in_zone(FilterZone::Exile)
                        .with_type(CardType::Instant)
                        .any_of(vec![
                            ObjectFilter::in_zone(FilterZone::Exile).with_type(CardType::Instant),
                            ObjectFilter::in_zone(FilterZone::Exile).with_keyword(Keyword::Flash),
                        ]),
                },
                lose(1, PlayerRef::Target(0)),
                lose(1, PlayerRef::Controller),
            ),
        ]),
    )
}
