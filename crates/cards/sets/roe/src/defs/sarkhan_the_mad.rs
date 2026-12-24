use crate::helpers::*;
use crate::ids::SARKHAN_THE_MAD;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sarkhan the Mad: 0: Reveal the top card of your library and put it into your hand. Sarkhan deals damage to himself equal to that card's mana value.
// −2: Target creature's controller sacrifices it, then that player creates a 5/5 red Dragon creature token with flying.
// −4: Each Dragon creature you control deals damage equal to its power to target player or planeswalker.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::planeswalker(SARKHAN_THE_MAD, "Sarkhan the Mad", "{3}{B}{R}", "Sarkhan", 7)
        .legendary()
        .with_ability(
            Ability::loyalty(
                0,
                vec![],
                Effect::seq(vec![
                    Effect::Reveal(top()),
                    Effect::ReturnToHand(top()).named("returned"),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Each(ObjectFilter::attached_self()),
                        amount: Amount::Quantity {
                            of: Objects::named("returned"),
                            what: Quantity::ManaValue,
                        },
                    },
                ]),
            )
            .with_text("0: Reveal the top card of your library and put it into your hand. Sarkhan deals damage to himself equal to that card's mana value."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::its_controller_sacrifices(Objects::Target(0)),
                    Effect::create_tokens_for(
                        PlayerRef::ControllerOfTarget(0),
                        token("m19", token_ids::DRAGON_5_5_RED),
                        Amount::Fixed(1),
                    ),
                ]),
            )
            .with_text("−2: Target creature's controller sacrifices it, then that player creates a 5/5 red Dragon creature token with flying."),
        )
        .with_ability(
            Ability::loyalty(
                -4,
                vec![TargetSpec::player_or_planeswalker()],
                // One instruction: every Dragon deals its damage at the same
                // time (one damage event), each its own power.
                Effect::DealDamage {
                    from: Objects::Matching(creatures_you_control().subtype("Dragon")),
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::DamageSource,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("−4: Each Dragon creature you control deals damage equal to its power to target player or planeswalker."),
        )
}
