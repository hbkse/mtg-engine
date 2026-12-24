use crate::helpers::*;
use crate::ids::CHANDRA_FLAMESHAPER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, ManaProduce, Objects, PlayUntil};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Chandra, Flameshaper: +2: Add {R}{R}{R}. Exile the top three cards of your library. Choose one. You may play that card this turn. +1: Create a token that's a copy of target creature you control, except it has haste and "At the beginning of the end step, sacrifice this token." −4: Chandra deals 8 damage divided as you choose among any number of target creatures and/or planeswalkers.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        CHANDRA_FLAMESHAPER,
        "Chandra, Flameshaper",
        "{5}{R}{R}",
        "Chandra",
        6,
    )
    .legendary()
    .with_ability(Ability::loyalty(
        2,
        vec![],
        Effect::seq(vec![
            Effect::produce(ManaProduce::Fixed(vec![Red, Red, Red])),
            may_play_top(3, Some(1), PlayUntil::EndOfTurn),
        ]),
    ).with_text("+2: Add {R}{R}{R}. Exile the top three cards of your library. Choose one. You may play that card this turn."))
    .with_ability(Ability::loyalty(
        1,
        vec![TargetSpec::creature().you_control()],
        Effect::CreateTokenCopies {
            attached_to: None,
            tapped: false,
            of: Objects::Target(0),
            count: Amount::Fixed(1),
            extra: vec![
                Ability::Keyword(Haste),
                Ability::triggered(
                    Trigger::step_begins(Step::End, Who::Any),
                    vec![],
                    Effect::sacrifice(Objects::This),
                ),
            ],
            extra_subtypes: vec![],
            player: None,
            except: Default::default(),
},
    ).with_text("+1: Create a token that's a copy of target creature you control, except it has haste and \"At the beginning of the end step, sacrifice this token.\""))
    .with_ability(Ability::loyalty(
        -4,
        vec![TargetSpec::creature_or_planeswalker().divided(8)],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    ).with_text("−4: Chandra deals 8 damage divided as you choose among any number of target creatures and/or planeswalkers."))
}
