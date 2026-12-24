use crate::helpers::*;
use crate::ids::CRACKLEBURR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Crackleburr: {U/R}{U/R}, {T}, Tap two untapped red creatures you control: This creature deals 3 damage to any target.
// {U/R}{U/R}, {Q}, Untap two tapped blue creatures you control: Return target creature to its owner's hand. ({Q} is the untap symbol.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRACKLEBURR, "Crackleburr", "{1}{U/R}{U/R}", &["Elemental"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{U/R}{U/R}"),
                    Cost::Tap,
                    // Rule 302.6: not a {T} cost, so these needn't be unsick.
                    Cost::tap_matching(creatures_you_control().color(Color::Red).tapped(false), 2),
                ],
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(3),
                },
            )
            .with_text("{U/R}{U/R}, {T}, Tap two untapped red creatures you control: This creature deals 3 damage to any target."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{U/R}{U/R}"),
                    Cost::Untap,
                    Cost::UntapMatching {
                        filter: creatures_you_control().color(Color::Blue),
                        count: 2,
                    },
                ],
                vec![TargetSpec::creature()],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{U/R}{U/R}, {Q}, Untap two tapped blue creatures you control: Return target creature to its owner's hand."),
        )
}
