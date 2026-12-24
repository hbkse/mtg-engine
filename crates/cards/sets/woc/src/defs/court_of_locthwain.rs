use crate::ids::COURT_OF_LOCTHWAIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COURT_OF_LOCTHWAIN, "Court of Locthwain", "{2}{B}{B}")
        .with_ability(
            Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
                .with_text("When this enchantment enters, you become the monarch."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::ExileWithSource(Objects::TopOfLibrary {
                        of: PlayerRef::Target(0),
                        count: Box::new(Amount::Fixed(1)),
                    })
                    .named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::WhileExiled,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms {
                            any_mana: true,
                            ..Default::default()
                        },
                    },
                    // Rules 601.3 / 607.2a: any one of them, chosen as it's cast.
                    Effect::when(
                        Condition::you_are_the_monarch(),
                        Effect::MayPlay {
                            what: Objects::Matching(
                                ObjectFilter::card_in_exile().exiled_with_source(),
                            ),
                            choose: None,
                            until: PlayUntil::EndOfTurn,
                            free: true,
                            cast_only: true,
                            terms: PlayTerms {
                                up_to: Some(1),
                                ..Default::default()
                            },
                        },
                    ),
                ]),
            )
            .with_text("At the beginning of your upkeep, exile the top card of target opponent's library. You may play that card for as long as it remains exiled, and mana of any type can be spent to cast it. If you're the monarch, until end of turn, you may cast a spell from among cards exiled with this enchantment without paying its mana cost."),
        )
}
