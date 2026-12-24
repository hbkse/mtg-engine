use crate::ids::ARNA_KENNERUD_SKYCAPTAIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Arna Kennerüd, Skycaptain: Flying, lifelink
// Ward—Discard a card.
// Whenever a modified creature you control attacks, double the number of each kind of counter on it. Then for each nontoken permanent attached to it, create a token that's a copy of that permanent attached to that creature.
pub fn card() -> CardDefinition {
    let it = || ObjectFilter::permanent().with(Predicate::Is(Objects::Triggering));
    let nontoken = || ObjectFilter::permanent().token(false);
    CardDefinition::creature(
        ARNA_KENNERUD_SKYCAPTAIN,
        "Arna Kennerüd, Skycaptain",
        "{2}{W}{U}{B}",
        &["Human", "Knight"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(Ability::ward_with(
        ResolutionCost::Discard { count: 1 },
        "Discard a card.",
    ))
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().you_control().modified(true)),
            vec![],
            Effect::seq(vec![
                Effect::DoubleCounters {
                    on: Objects::Triggering,
                    counter: None,
                },
                Effect::CreateTokenCopies {
                    // Rule 608.2h: once it's gone, what was attached to it.
                    of: Objects::Matching(ObjectFilter::permanent().any_of(vec![
                        nontoken().attached_to(it()),
                        nontoken().was_attached_to(it()),
                    ])),
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
                    tapped: false,
                    attached_to: Some(Objects::Triggering),
                },
            ]),
        )
        .with_text("Whenever a modified creature you control attacks, double the number of each kind of counter on it. Then for each nontoken permanent attached to it, create a token that's a copy of that permanent attached to that creature."),
    )
}
