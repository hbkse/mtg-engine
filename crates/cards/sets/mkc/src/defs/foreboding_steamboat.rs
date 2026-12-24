use crate::ids::FOREBODING_STEAMBOAT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Foreboding Steamboat: When this Vehicle enters, each player chooses two nontoken, non-Vehicle creatures they control. Exile them until this Vehicle leaves the battlefield.
// Whenever this Vehicle attacks, put a card exiled with it into its owner's graveyard. If you do, investigate.
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FOREBODING_STEAMBOAT, "Foreboding Steamboat", "{3}{B}{B}")
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 7)
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                // Rules 101.4, 608.2e: each player chooses in turn order,
                // then every creature chosen is exiled at the same time.
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: ObjectFilter::creature()
                            .token(false)
                            .not_subtype("Vehicle")
                            .controlled_by_that_player(),
                        count: Amount::Fixed(2),
                        add_to_chosen: true,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }),
                }
                .named("chosen"),
                Effect::Exile {
                    what: Objects::named("chosen"),
                    until_source_leaves: true,
                },
            ]))
            .with_text("When this Vehicle enters, each player chooses two nontoken, non-Vehicle creatures they control. Exile them until this Vehicle leaves the battlefield."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    // Rule 607.2a: one of the cards its first ability exiled.
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_exile().exiled_with_source(),
                        1,
                    )
                    .named("card"),
                    Effect::PutIntoGraveyard(Objects::named("card")).named("put"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("put"),
                            n: 1,
                        },
                        Effect::investigate(),
                    ),
                ]),
            )
            .with_text("Whenever this Vehicle attacks, put a card exiled with it into its owner's graveyard. If you do, investigate."),
        )
        .with_ability(Ability::crew(2))
}
