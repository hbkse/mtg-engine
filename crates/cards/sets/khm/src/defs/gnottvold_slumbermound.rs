use crate::helpers::*;
use crate::ids::GNOTTVOLD_SLUMBERMOUND;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::Red;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gnottvold Slumbermound: This land enters tapped.
// {T}: Add {R}.
// {3}{R}{G}{G}, {T}, Sacrifice this land: Destroy target land. Create a 4/4 green Troll Warrior creature token with trample.
pub fn card() -> CardDefinition {
    CardDefinition::land(GNOTTVOLD_SLUMBERMOUND, "Gnottvold Slumbermound")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Red))
        .with_ability(
            Ability::activated(
                vec![mana("{3}{R}{G}{G}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Target(0)),
                    Effect::create_tokens(token("khm", token_ids::TROLL_WARRIOR), 1),
                ]),
            )
            .with_text("{3}{R}{G}{G}, {T}, Sacrifice this land: Destroy target land. Create a 4/4 green Troll Warrior creature token with trample."),
        )
}
