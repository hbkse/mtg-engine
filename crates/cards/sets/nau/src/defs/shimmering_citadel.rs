use crate::helpers::*;
use crate::ids::SHIMMERING_CITADEL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::ManaType;

// Shimmering Citadel: This land enters tapped.
// {T}: Add {W} or {U}.
// Exhaust — {3}{W}{U}, {T}: You draw two cards and gain 1 life. Put a depletion counter on this land. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::land(SHIMMERING_CITADEL, "Shimmering Citadel")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::White, ManaType::Blue]))
        .with_ability(
            Ability::exhaust(
                vec![mana("{3}{W}{U}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::draw(2),
                    Effect::gain_life(1),
                    put_counters(Objects::This, named("depletion"), 1),
                ]),
                false,
            )
            .with_text("Exhaust — {3}{W}{U}, {T}: You draw two cards and gain 1 life. Put a depletion counter on this land."),
        )
}
