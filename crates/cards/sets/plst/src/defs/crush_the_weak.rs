use crate::ids::CRUSH_THE_WEAK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Crush the Weak: Crush the Weak deals 2 damage to each creature. If a creature dealt damage this way would die this turn, exile it instead.
// Foretell {R}
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRUSH_THE_WEAK, "Crush the Weak", "{2}{R}")
        .with_ability(Ability::foretell("{R}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::creature()),
                    amount: Amount::Fixed(2),
                }
                .named("damaged"),
                Effect::exile_instead_of_dying(Objects::Matching(
                    ObjectFilter::creature().among(Objects::named("damaged")),
                )),
            ]),
        )
}
