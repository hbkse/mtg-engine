use crate::ids::REVEILLARK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reveillark: Flying
// When this creature leaves the battlefield, return up to two target creature cards with power 2 or less from your graveyard to the battlefield.
// Evoke {5}{W} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(REVEILLARK, "Reveillark", "{4}{W}", &["Elemental"], 4, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::leaves_battlefield(ObjectFilter::attached_self()),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .max_power(2)
                        .you_control(),
                )
                .up_to(Amount::Fixed(2))],
                Effect::put_onto_battlefield(Objects::EachTarget),
            )
            .with_text("When this creature leaves the battlefield, return up to two target creature cards with power 2 or less from your graveyard to the battlefield."),
        )
        .evoke("{5}{W}")
}
