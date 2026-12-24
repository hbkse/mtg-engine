use crate::helpers::*;
use crate::ids::GRIMGRIN_CORPSE_BORN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Grimgrin, Corpse-Born: Grimgrin enters tapped and doesn't untap during your untap step.
// Sacrifice another creature: Untap Grimgrin and put a +1/+1 counter on it.
// Whenever Grimgrin attacks, destroy target creature defending player controls, then put a +1/+1 counter on Grimgrin.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRIMGRIN_CORPSE_BORN, "Grimgrin, Corpse-Born", "{3}{U}{B}", &["Zombie", "Warrior"], 5, 5)
        .legendary()
        .with_ability(Ability::Static(StaticAbility::EntersTapped {
            filter: ObjectFilter::attached_self(),
        }))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(ObjectFilter::creature().other())],
                vec![],
                Effect::seq(vec![Effect::Untap(Objects::This), plus_one(Objects::This, 1)]),
            )
            .with_text("Sacrifice another creature: Untap Grimgrin and put a +1/+1 counter on it."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
                )],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Target(0)),
                    plus_one(Objects::This, 1),
                ]),
            )
            .with_text("Whenever Grimgrin attacks, destroy target creature defending player controls, then put a +1/+1 counter on Grimgrin."),
        )
}
