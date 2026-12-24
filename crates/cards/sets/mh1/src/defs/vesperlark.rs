use crate::ids::VESPERLARK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vesperlark: Flying
// When this creature leaves the battlefield, return target creature card with power 1 or less from your graveyard to the battlefield.
// Evoke {1}{W} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(VESPERLARK, "Vesperlark", "{2}{W}", &["Elemental"], 2, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::leaves_battlefield(ObjectFilter::attached_self()),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .max_power(1)
                        .you_own(),
                )],
                Effect::put_onto_battlefield(Objects::Target(0)),
            )
            .with_text("When this creature leaves the battlefield, return target creature card with power 1 or less from your graveyard to the battlefield."),
        )
        .evoke("{1}{W}")
}
