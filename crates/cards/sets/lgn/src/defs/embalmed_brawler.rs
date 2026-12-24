use crate::ids::EMBALMED_BRAWLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Embalmed Brawler: Amplify 1 (As this creature enters, put a +1/+1 counter on it for each Zombie card you reveal in your hand.)
// Whenever this creature attacks or blocks, you lose 1 life for each +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EMBALMED_BRAWLER, "Embalmed Brawler", "{2}{B}", &["Zombie"], 2, 2)
        .with_ability(Ability::amplify(1))
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_attacks(),
                    Trigger::Blocks { what: ObjectFilter::attached_self(), each_creature: false, blocked: None },
                ]),
                vec![],
                Effect::LoseLife { player: PlayerRef::Controller, amount: Amount::Quantity { of: Objects::This, what: Quantity::Counters(CounterKind::PlusOnePlusOne) } },
            )
            .with_text("Whenever this creature attacks or blocks, you lose 1 life for each +1/+1 counter on it."),
        )
}
