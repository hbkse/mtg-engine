use crate::helpers::*;
use crate::ids::BRALLIN_SKYSHARK_RIDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Brallin, Skyshark Rider: Partner with Shabraz, the Skyshark (When this creature enters, target player may put Shabraz into their hand from their library, then shuffle.)
// Whenever you discard a card, put a +1/+1 counter on Brallin and it deals 1 damage to each opponent.
// {R}: Target Shark gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRALLIN_SKYSHARK_RIDER, "Brallin, Skyshark Rider", "{3}{R}", &["Human", "Shaman"], 3, 3)
        .legendary()
        .partner_with("Shabraz, the Skyshark")
        .with_ability(
            Ability::triggered(
                Trigger::discards(Who::You),
                vec![],
                Effect::seq(vec![
                    plus_one_counter_on(Objects::This),
                    damage_each_opponent(1),
                ]),
            )
            .with_text("Whenever you discard a card, put a +1/+1 counter on Brallin and it deals 1 damage to each opponent."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{R}")],
                vec![TargetSpec::object(ObjectFilter::permanent().subtype("Shark"))],
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            )
            .with_text("{R}: Target Shark gains trample until end of turn."),
        )
}
