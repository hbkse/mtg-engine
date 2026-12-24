use crate::ids::EXOCRINE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Exocrine: Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when it enters.)
// Bio-plasmic Barrage — When this creature enters, it deals X damage to each player and each other creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EXOCRINE, "Exocrine", "{X}{2}{R}", &["Tyranid"], 2, 2)
        .ravenous()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Several(vec![
                        DamageTo::Players(PlayerRef::EachPlayer),
                        DamageTo::Each(ObjectFilter::creature().other()),
                    ]),
                    // Rule 107.3m: the X chosen as it was cast.
                    amount: Amount::X,
                },
            )
            .with_text("Bio-plasmic Barrage — When this creature enters, it deals X damage to each player and each other creature."),
        )
}
