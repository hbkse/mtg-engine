use crate::ids::MIRAGE_PHALANX;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, KeywordAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::turn::Step;

// Mirage Phalanx: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as Mirage Phalanx is paired with another creature, each of those creatures has "At the beginning of combat on your turn, create a token that's a copy of this creature, except it has haste and loses soulbond. Exile it at end of combat."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIRAGE_PHALANX,
        "Mirage Phalanx",
        "{4}{R}{R}",
        &["Human", "Soldier"],
        4,
        4,
    )
    .soulbond()
    .with_ability(Ability::paired_creatures_have(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::CreateTokenCopies {
                    of: Objects::This,
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    tapped: false,
                    // Rule 707.9b.
                    except: CopyExceptions {
                        add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                        without_keyword_abilities: vec![KeywordAbility::Soulbond],
                        ..Default::default()
                    },
                    attached_to: None,
                }
                .named("created"),
                Effect::Delayed {
                    at: DelayedAt::EndOfCombat,
                    effect: Box::new(Effect::exile(Objects::named("created"))),
                    targets: vec![],
                    this_turn: false,
                },
            ]),
        )
        .with_text("At the beginning of combat on your turn, create a token that's a copy of this creature, except it has haste and loses soulbond. Exile it at end of combat."),
    ))
}
