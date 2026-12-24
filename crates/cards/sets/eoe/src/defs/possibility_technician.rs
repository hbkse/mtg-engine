use crate::ids::POSSIBILITY_TECHNICIAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::target::ObjectFilter;

// Possibility Technician: Whenever this creature or another Kavu you control enters, exile the top card of your library. For as long as that card remains exiled, you may play it if you control a Kavu.
// Warp {1}{R} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POSSIBILITY_TECHNICIAN,
        "Possibility Technician",
        "{2}{R}",
        &["Kavu", "Artificer"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().you_control().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().subtype("Kavu"),
            ])),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms {
                        condition: Some(you_control_a_kavu()),
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("Whenever this creature or another Kavu you control enters, exile the top card of your library. For as long as that card remains exiled, you may play it if you control a Kavu."),
    )
    .with_ability(Ability::warp("{1}{R}"))
}

/// "If you control a Kavu".
fn you_control_a_kavu() -> Condition {
    Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::permanent().you_control().subtype("Kavu")),
            what: Aggregate::Count,
        },
        n: 1,
    }
}
