use crate::ids::BURNING_OF_XINYE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Burning of Xinye: You destroy four lands you control, then target opponent destroys four lands they control. Then Burning of Xinye deals 4 damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BURNING_OF_XINYE, "Burning of Xinye", "{4}{R}{R}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            // Rule 608.2d: a player can't choose to destroy what can't be destroyed.
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control()
                    .without_keyword(Keyword::Indestructible),
                4,
            )
            .named("yours"),
            Effect::Destroy(Objects::named("yours")),
            Effect::choose_objects(
                PlayerRef::Target(0),
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .controlled_by_target(0)
                    .without_keyword(Keyword::Indestructible),
                4,
            )
            .named("theirs"),
            Effect::Destroy(Objects::named("theirs")),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::Fixed(4),
            },
        ]),
    )
}
