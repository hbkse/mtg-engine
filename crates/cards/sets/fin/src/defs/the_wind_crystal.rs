use crate::helpers::*;
use crate::ids::THE_WIND_CRYSTAL;
use mtg_engine_core::ability::{
    Ability, Cost, Instead,
    Keyword::{Flying, Lifelink},
    ProposedEvent, StaticAbility, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// The Wind Crystal: White spells you cast cost {1} less to cast.
// If you would gain life, you gain twice that much life instead.
// {4}{W}{W}, {T}: Creatures you control gain flying and lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_WIND_CRYSTAL, "The Wind Crystal", "{2}{W}{W}")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().color(Color::White),
            amount: 1,
            per: None,
        }))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::life_gained(Who::You),
            instead: Instead::Double,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{4}{W}{W}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Matching(creatures_you_control()), Flying),
                    Effect::gain_keyword(Objects::Matching(creatures_you_control()), Lifelink),
                ]),
            )
            .with_text(
                "{4}{W}{W}, {T}: Creatures you control gain flying and lifelink until end of turn.",
            ),
        )
}
