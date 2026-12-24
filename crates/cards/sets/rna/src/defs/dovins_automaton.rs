use crate::helpers::*;
use crate::ids::DOVINS_AUTOMATON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Dovin's Automaton: As long as you control a Dovin planeswalker, this creature gets +2/+2 and has vigilance. (Attacking doesn't cause it to tap.)
pub fn card() -> CardDefinition {
    let dovin = || {
        control_at_least(
            ObjectFilter::permanent()
                .with_type(CardType::Planeswalker)
                .subtype("Dovin")
                .you_control(),
            1,
        )
    };
    CardDefinition::creature(
        DOVINS_AUTOMATON,
        "Dovin's Automaton",
        "{4}",
        &["Homunculus"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(self_static(
        dovin(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(self_static(
        dovin(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Vigilance)),
        },
    ))
}
