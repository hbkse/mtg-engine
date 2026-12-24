use crate::helpers::*;
use crate::ids::MAGMA_OPUS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Magma Opus: Magma Opus deals 4 damage divided as you choose among any number of targets. Tap two target permanents. Create a 4/4 blue and red Elemental creature token. Draw two cards.
// {U/R}{U/R}, Discard this card: Create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAGMA_OPUS, "Magma Opus", "{6}{U}{R}")
        .spell(
            // The two permanents to tap are listed first so that their
            // indices don't depend on how many damage targets are chosen.
            vec![
                TargetSpec::object(ObjectFilter::permanent()),
                TargetSpec::object(ObjectFilter::permanent()),
                TargetSpec::any_target().divided(4).separate_word(),
            ],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::EachTargetFrom(2),
                    amount: Amount::Listings,
                },
                Effect::Tap(Objects::Target(0)),
                Effect::Tap(Objects::Target(1)),
                Effect::create_tokens(token("stx", token_ids::ELEMENTAL_4_4_BLUE_RED), 1),
                Effect::draw(2),
            ]),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{U/R}{U/R}"), Cost::DiscardThis],
                vec![],
                Effect::create_tokens(token("stx", token_ids::TREASURE), 1),
            )
            .with_text("{U/R}{U/R}, Discard this card: Create a Treasure token."),
        )
}
