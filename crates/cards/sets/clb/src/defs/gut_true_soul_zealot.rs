use crate::helpers::*;
use crate::ids::GUT_TRUE_SOUL_ZEALOT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gut, True Soul Zealot: Whenever you attack, you may sacrifice another creature or an artifact. If you do, create a 4/1 black Skeleton creature token with menace that's tapped and attacking. (It can't be blocked except by two or more creatures.)
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GUT_TRUE_SOUL_ZEALOT, "Gut, True Soul Zealot", "{2}{R}", &["Goblin", "Shaman"], 2, 2)
    .legendary()
    .with_keywords(&[Keyword::ChooseABackground])
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    // "Another" is about the creature: if Gut is an
                    // artifact, it may be sacrificed (ruling).
                    filter: ObjectFilter::permanent().you_control().any_of(vec![
                        ObjectFilter::creature().other(),
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                    ]),
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::create_tokens(token("clb", token_ids::SKELETON_4_1_BLACK), 1)
                        .tapped()
                        .named("created"),
                    // Rule 508.4: it enters attacking.
                    Effect::PutIntoCombatAttacking(Objects::named("created")),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever you attack, you may sacrifice another creature or an artifact. If you do, create a 4/1 black Skeleton creature token with menace that's tapped and attacking."),
    )
}
