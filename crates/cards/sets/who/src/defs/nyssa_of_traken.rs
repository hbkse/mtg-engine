use crate::ids::NYSSA_OF_TRAKEN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nyssa of Traken: You have no maximum hand size.
// Sonic Booster — Whenever Nyssa of Traken attacks, sacrifice any number of artifacts. When you sacrifice one or more artifacts this way, tap up to that many target creatures and draw that many cards.
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(NYSSA_OF_TRAKEN, "Nyssa of Traken", "{3}{U}", &["Human", "Scientist"], 3, 4)
        .legendary()
        .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::choose_any_number(
                        PlayerRef::Controller,
                        ObjectFilter::permanent().with_type(CardType::Artifact).you_control(),
                    )
                    .named("chosen"),
                    Effect::sacrifice(Objects::named("chosen")).named("sacrificed"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("sacrificed"),
                            n: 1,
                        },
                        // Rule 603.12: the targets are chosen once they've
                        // been sacrificed.
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::creature().up_to(Amount::named("sacrificed"))],
                            effect: Box::new(Effect::seq(vec![
                                Effect::Tap(Objects::EachTarget),
                                Effect::DrawCards {
                                    player: PlayerRef::Controller,
                                    count: Amount::named("sacrificed"),
                                },
                            ])),
                        },
                    ),
                ]),
            )
            .with_text("Sonic Booster — Whenever Nyssa of Traken attacks, sacrifice any number of artifacts. When you sacrifice one or more artifacts this way, tap up to that many target creatures and draw that many cards."),
        )
        .with_keywords(&[Keyword::DoctorsCompanion])
}
