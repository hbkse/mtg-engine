use crate::ids::ELITE_SPELLBINDER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayTerms, PlayUntil, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elite Spellbinder: Flying
// When this creature enters, look at target opponent's hand. You may exile a nonland card from it. For as long as that card remains exiled, its owner may play it. A spell cast this way costs {2} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELITE_SPELLBINDER,
        "Elite Spellbinder",
        "{2}{W}",
        &["Human", "Cleric"],
        3,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                Effect::MayPlay {
                    what: Objects::named("taken"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms {
                        player: Some(PlayerRef::Target(0)),
                        extra_generic: 2,
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("When this creature enters, look at target opponent's hand. You may exile a nonland card from it. For as long as that card remains exiled, its owner may play it. A spell cast this way costs {2} more to cast."),
    )
}
