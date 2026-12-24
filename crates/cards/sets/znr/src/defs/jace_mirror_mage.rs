use crate::ids::JACE_MIRROR_MAGE;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;

// Jace, Mirror Mage: Kicker {2}
// When Jace enters, if Jace was kicked, create a token that's a copy of Jace, except it's not legendary and its starting loyalty is 1.
// +1: Scry 2.
// 0: Draw a card and reveal it. Remove a number of loyalty counters equal to that card's mana value from Jace.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(JACE_MIRROR_MAGE, "Jace, Mirror Mage", "{1}{U}{U}", "Jace", 4)
        .legendary()
        .with_ability(Ability::kicker("{2}"))
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::Kicked,
                vec![],
                Effect::CreateTokenCopies {
                    attached_to: None,
                    tapped: false,
                    of: Objects::This,
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: CopyExceptions {
                        not_legendary: true,
                        starting_loyalty: Some(1),
                        ..Default::default()
                    },
},
            )
            .with_text("When Jace enters, if Jace was kicked, create a token that's a copy of Jace, except it's not legendary and its starting loyalty is 1."),
        )
        .with_ability(
            Ability::loyalty(1, vec![], Effect::scry(2)).with_text("+1: Scry 2."),
        )
        .with_ability(
            Ability::loyalty(
                0,
                vec![],
                Effect::seq(vec![
                    Effect::DrawAndReveal {
                        player: PlayerRef::Controller,
                    }
                    .named("drawn"),
                    // None if the draw was replaced (rule 121.6c).
                    Effect::RemoveCounters {
                        from: Objects::This,
                        counter: CounterKind::Loyalty,
                        count: Amount::Aggregate {
                            over: Objects::named("drawn"),
                            what: Aggregate::TotalManaValue,
                        },
                    },
                ]),
            )
            .with_text("0: Draw a card and reveal it. Remove a number of loyalty counters equal to that card's mana value from Jace."),
        )
}
