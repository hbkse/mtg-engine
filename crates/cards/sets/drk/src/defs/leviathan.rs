use crate::ids::LEVIATHAN;
use mtg_engine_core::ability::{
    Ability, Cost, Keyword::*, Restriction, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Leviathan: Trample
// This creature enters tapped and doesn't untap during your untap step.
// At the beginning of your upkeep, you may sacrifice two Islands. If you do, untap this creature.
// This creature can't attack unless you sacrifice two Islands. (This cost is paid as attackers are declared.)
pub fn card() -> CardDefinition {
    let island = || ObjectFilter::permanent().subtype("Island");
    CardDefinition::creature(
        LEVIATHAN,
        "Leviathan",
        "{5}{U}{U}{U}{U}",
        &["Leviathan"],
        10,
        10,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::enters_tapped())
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::SacrificeSeveral {
                    filter: island().you_control(),
                    count: 2,
                },
                then: Some(Box::new(Effect::Untap(Objects::This))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your upkeep, you may sacrifice two Islands. If you do, untap this creature."),
    )
    // Rule 508.1h: a cost to attack that isn't mana.
    .with_ability(Ability::Static(StaticAbility::cost_to_attack(
ObjectFilter::attached_self(),
Who::Any,
ManaCost::default(),
)
.or_planeswalkers()
.with_other_costs(vec![
            Cost::SacrificeMatching(island()),
            Cost::SacrificeMatching(island()),
        ])))
}
