use crate::ids::TOLL_OF_THE_INVASION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Toll of the Invasion: Target opponent reveals their hand. You choose a nonland card from it. That player discards that card.
// Amass Zombies 1. (Put a +1/+1 counter on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TOLL_OF_THE_INVASION, "Toll of the Invasion", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
            Effect::amass_you("Zombie", 1),
        ]),
    )
}
