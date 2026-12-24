use crate::helpers::*;
use crate::ids::IRON_FIST_HERO_FOR_HIRE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Iron Fist, Hero for Hire: Trample
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Power-up — {7}{R}: Iron Fist deals 5 damage divided as you choose among up to five targets. Put five +1/+1 counters on Iron Fist. (Activate each power-up ability only once. Reduce the cost by his mana cost if he entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(IRON_FIST_HERO_FOR_HIRE, "Iron Fist, Hero for Hire", "{1}{R}", &["Human", "Mercenary", "Hero"], 2, 2)
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::power_up(
            vec![mana("{7}{R}")],
            vec![TargetSpec::any_target().divided_among_up_to(5, 5)],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::EachTarget,
                    amount: Amount::Listings,
                },
                Effect::plus_one_counters_on_self(5),
            ]),
        )
        .with_text("Power-up — {7}{R}: Iron Fist deals 5 damage divided as you choose among up to five targets. Put five +1/+1 counters on Iron Fist."),
    )
}
