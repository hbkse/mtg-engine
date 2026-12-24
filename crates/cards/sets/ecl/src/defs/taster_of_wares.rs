use crate::ids::TASTER_OF_WARES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Taster of Wares: When this creature enters, target opponent reveals X cards from their hand, where X is the number of Goblins you control. You choose one of those cards. That player exiles it. If an instant or sorcery card is exiled this way, you may cast it for as long as you control this creature, and mana of any type can be spent to cast that spell.
pub fn card() -> CardDefinition {
    let goblins = Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::permanent().you_control().subtype("Goblin")),
        what: Aggregate::Count,
    };
    let their_hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0));
    CardDefinition::creature(
        TASTER_OF_WARES,
        "Taster of Wares",
        "{2}{B}",
        &["Goblin", "Warlock"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                // Rule 608.2d: the opponent picks the X cards they reveal,
                // X computed now.
                Effect::ChooseObjects {
                    chooser: PlayerRef::Target(0),
                    filter: their_hand(),
                    count: goblins,
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }.named("chosen"),
                Effect::choose_objects(
                    PlayerRef::Controller,
                    their_hand().among(Objects::named("chosen")),
                    1,
                ).named("picked"),
                Effect::exile(Objects::named("picked")).named("exiled"),
                Effect::If {
                    condition: Condition::Matches {
                        what: Objects::named("exiled"),
                        filter: ObjectFilter::in_zone(FilterZone::Exile)
                            .any_type(&[CardType::Instant, CardType::Sorcery]),
                    },
                    then: Box::new(Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::WhileYouControlSource,
                        free: false,
                        cast_only: true,
                        terms: PlayTerms {
                            any_mana: true,
                            ..Default::default()
                        },
                    }),
                    otherwise: None,
                },
            ]),
        )
        .with_text("When this creature enters, target opponent reveals X cards from their hand, where X is the number of Goblins you control. You choose one of those cards. That player exiles it. If an instant or sorcery card is exiled this way, you may cast it for as long as you control this creature, and mana of any type can be spent to cast that spell."),
    )
}
