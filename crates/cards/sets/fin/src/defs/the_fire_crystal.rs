use crate::helpers::*;
use crate::ids::THE_FIRE_CRYSTAL;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Fire Crystal: Red spells you cast cost {1} less to cast.
// Creatures you control have haste.
// {4}{R}{R}, {T}: Create a token that's a copy of target creature you control. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_FIRE_CRYSTAL, "The Fire Crystal", "{2}{R}{R}")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().color(Color::Red),
            amount: 1,
            per: None,
        }))
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Haste))
        .with_ability(
            Ability::activated(
                vec![mana("{4}{R}{R}"), Cost::Tap],
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        of: Objects::Target(0),
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: Default::default(),
                        tapped: false,
}.named("created"),
                    // Rule 603.7c: "it" is the token this ability created,
                    // fixed now, whether or not the Crystal is still around.
                    at_next_end_step(Effect::sacrifice(Objects::named("created"))),
                ]),
            )
            .with_text("{4}{R}{R}, {T}: Create a token that's a copy of target creature you control. Sacrifice it at the beginning of the next end step."),
        )
}
