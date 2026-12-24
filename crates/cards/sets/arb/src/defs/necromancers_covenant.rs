use crate::helpers::*;
use crate::ids::NECROMANCERS_COVENANT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Necromancer's Covenant: When this enchantment enters, exile all creature cards from target player's graveyard, then create a 2/2 black Zombie creature token for each card exiled this way.
// Zombies you control have lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NECROMANCERS_COVENANT, "Necromancer's Covenant", "{3}{W}{B}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    Effect::exile(Objects::Matching(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Creature)
                            .owned_by(ControllerFilter::TargetPlayer(0)),
                    )).named("exiled"),
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("arb", token_ids::ZOMBIE_2_2_BLACK),
                        Amount::named("exiled"),
                    ),
                ]),
            )
            .with_text("When this enchantment enters, exile all creature cards from target player's graveyard, then create a 2/2 black Zombie creature token for each card exiled this way."),
        )
        .with_ability(Ability::grant(
            ObjectFilter::permanent().subtype("Zombie").you_control(),
            Keyword::Lifelink,
        ))
}
